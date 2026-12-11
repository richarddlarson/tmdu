//! Copying text to the clipboard (spec 12 §7, D-074). On the user's own computer tmdu hands the
//! text to the system's clipboard tool; over SSH, or when no tool works, it asks the terminal to
//! copy it with the OSC 52 sequence, which reaches the clipboard of the computer the user sits at.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How the text was copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The system's clipboard tool took it.
    System,
    /// It was sent to the terminal as OSC 52; whether the terminal allowed it can't be known.
    Terminal,
}

/// A clipboard tool: the program, its arguments, an environment variable to set, and the text as
/// the tool reads it.
#[derive(Debug, PartialEq, Eq)]
struct Tool {
    program: PathBuf,
    args: &'static [&'static str],
    env: Option<(&'static str, &'static str)>,
    input: Vec<u8>,
}

/// A tool that hasn't finished by then is stopped, and the terminal is asked instead.
const TIMEOUT: Duration = Duration::from_secs(2);

/// Copies `text`, by the first route that works.
pub fn copy(text: &str) -> Route {
    let var = |name: &str| std::env::var_os(name);
    if !remote(&var) {
        for tool in tools(text, &var) {
            if run(&tool) {
                return Route::System;
            }
        }
    }
    // A terminal that doesn't know the sequence ignores it, so a failed write is the only error,
    // and the explorer's next redraw reports that one.
    let _ = write_terminal(text);
    Route::Terminal
}

/// Whether tmdu runs in an SSH session, where the system's tools would fill the remote
/// computer's clipboard instead of the user's.
fn remote(var: &impl Fn(&str) -> Option<OsString>) -> bool {
    ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"]
        .iter()
        .any(|name| var(name).is_some_and(|v| !v.is_empty()))
}

/// The clipboard tools to try on Windows, in order.
#[cfg(windows)]
fn tools(text: &str, var: &impl Fn(&str) -> Option<OsString>) -> Vec<Tool> {
    // clip.exe reads UTF-16 when the text starts with its byte-order mark, and the system's code
    // page otherwise. It is run from the system folder, never found on PATH.
    let system = var("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    let mut input = vec![0xFF, 0xFE];
    input.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    vec![Tool {
        program: system.join("System32").join("clip.exe"),
        args: &[],
        env: None,
        input,
    }]
}

/// The clipboard tools to try on macOS, in order.
#[cfg(target_os = "macos")]
fn tools(text: &str, _var: &impl Fn(&str) -> Option<OsString>) -> Vec<Tool> {
    // pbcopy reads text in the locale's encoding, which is unset in some sessions.
    vec![Tool {
        program: PathBuf::from("/usr/bin/pbcopy"),
        args: &[],
        env: Some(("LC_CTYPE", "UTF-8")),
        input: text.as_bytes().to_vec(),
    }]
}

/// The clipboard tools to try on Linux and other Unix systems, in order: the Wayland tool in a
/// Wayland session, the X11 ones under X11 (also `XWayland`). They are found on `PATH`.
#[cfg(all(unix, not(target_os = "macos")))]
fn tools(text: &str, var: &impl Fn(&str) -> Option<OsString>) -> Vec<Tool> {
    let set = |name: &str| var(name).is_some_and(|v| !v.is_empty());
    let tool = |program: &str, args| Tool {
        program: PathBuf::from(program),
        args,
        env: None,
        input: text.as_bytes().to_vec(),
    };
    let mut tools = Vec::new();
    if set("WAYLAND_DISPLAY") {
        tools.push(tool("wl-copy", &[]));
    }
    if set("DISPLAY") {
        tools.push(tool("xclip", &["-selection", "clipboard"]));
        tools.push(tool("xsel", &["--clipboard", "--input"]));
    }
    tools
}

/// Runs a tool with the text on its standard input and nothing else connected, so it can't
/// write over the explorer. True if it took the text: it ran, read it all, and exited cleanly.
fn run(tool: &Tool) -> bool {
    let mut command = Command::new(&tool.program);
    command
        .args(tool.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some((name, value)) = tool.env {
        command.env(name, value);
    }
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    // Dropping the pipe after writing ends the tool's input.
    let wrote = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(&tool.input).is_ok());
    let deadline = Instant::now() + TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return wrote && status.success(),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// Asks the terminal to put `text` on the clipboard (OSC 52).
fn write_terminal(text: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(osc52(text).as_bytes())?;
    out.flush()
}

/// The OSC 52 sequence that sets the clipboard (`c`) to `text`, ended by BEL, which more
/// terminals accept than ST.
fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

/// Standard Base64 with padding (RFC 4648 §4).
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let pairs: Vec<(String, OsString)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        }
    }

    #[test]
    fn base64_matches_rfc_4648() {
        let cases = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];
        for (text, want) in cases {
            assert_eq!(base64(text.as_bytes()), want, "{text:?}");
        }
        assert_eq!(base64(&[0xFF, 0xFE, 0xFD]), "//79");
    }

    #[test]
    fn osc52_carries_the_text_as_base64() {
        assert_eq!(osc52("/tmp/a b"), "\x1b]52;c;L3RtcC9hIGI=\x07");
        assert_eq!(osc52("naïve"), "\x1b]52;c;bmHDr3Zl\x07");
    }

    #[test]
    fn ssh_sessions_are_remote() {
        assert!(!remote(&env(&[])));
        assert!(!remote(&env(&[("SSH_TTY", "")])));
        assert!(remote(&env(&[(
            "SSH_CONNECTION",
            "10.0.0.2 51234 10.0.0.1 22"
        )])));
        assert!(remote(&env(&[("SSH_TTY", "/dev/pts/3")])));
    }

    #[cfg(windows)]
    #[test]
    fn windows_uses_clip_from_the_system_folder_in_utf16() {
        let tools = tools("C:\\é", &env(&[("SystemRoot", r"D:\Win")]));
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].program, PathBuf::from(r"D:\Win\System32\clip.exe"));
        assert_eq!(
            tools[0].input,
            [0xFF, 0xFE, b'C', 0, b':', 0, b'\\', 0, 0xE9, 0]
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_uses_pbcopy_in_utf8() {
        let tools = tools("/é", &env(&[]));
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].program, PathBuf::from("/usr/bin/pbcopy"));
        assert_eq!(tools[0].env, Some(("LC_CTYPE", "UTF-8")));
        assert_eq!(tools[0].input, "/é".as_bytes());
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn linux_picks_tools_for_the_display_server() {
        let programs = |pairs: &[(&str, &str)]| -> Vec<PathBuf> {
            tools("/a", &env(pairs))
                .into_iter()
                .map(|t| t.program)
                .collect()
        };
        assert!(programs(&[]).is_empty(), "no display: only the terminal");
        assert_eq!(
            programs(&[("WAYLAND_DISPLAY", "wayland-0")]),
            ["wl-copy"].map(PathBuf::from)
        );
        assert_eq!(
            programs(&[("DISPLAY", ":0")]),
            ["xclip", "xsel"].map(PathBuf::from)
        );
        assert_eq!(
            programs(&[("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":0")]),
            ["wl-copy", "xclip", "xsel"].map(PathBuf::from)
        );
    }

    /// A tool that runs and exits cleanly took the text; one that is missing, fails, or doesn't
    /// read it did not.
    #[cfg(unix)]
    #[test]
    fn tools_succeed_only_when_they_exit_cleanly() {
        let tool = |program: &str, args: &'static [&'static str]| Tool {
            program: PathBuf::from(program),
            args,
            env: None,
            input: b"/a".to_vec(),
        };
        assert!(run(&tool("cat", &[])));
        assert!(!run(&tool("false", &[])));
        assert!(!run(&tool("/nonexistent/tmdu-clipboard-tool", &[])));
    }
}
