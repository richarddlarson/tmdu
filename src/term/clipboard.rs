//! Copying text to the clipboard (spec 12 §7, D-074, D-075). Beta (D-076).
//!
//! On the user's own computer tmdu sets the system clipboard itself, through `arboard`: the
//! Windows clipboard, the macOS pasteboard, or the X11 clipboard (a Wayland session tries
//! `wl-copy` first). Over SSH, or when that fails, it asks the terminal to copy the text with the
//! OSC 52 sequence, which reaches the clipboard of the computer the user sits at. Whether the
//! terminal will do so is asked once, when the explorer starts, and only when the terminal route
//! is the one expected.

use std::ffi::OsString;
use std::io::{self, Write};

/// How the text was copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The system clipboard took it.
    System,
    /// It was sent to a terminal that said it can set the clipboard.
    Terminal,
    /// It was sent to the terminal, which didn't say it can set the clipboard, so it may have
    /// been ignored.
    Unconfirmed,
}

/// Whether the terminal said it can set the clipboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// Its device attributes list 52, or its `Ms` capability is OSC 52.
    Yes,
    /// It wasn't asked, didn't answer in time, or didn't say so.
    Unknown,
}

/// The clipboard, for the explorer's lifetime. Under X11 the copied text lives in this process
/// until another program copies something: dropping the clipboard when the explorer ends hands
/// the text to the desktop's clipboard manager, if one runs, so it stays after tmdu exits.
pub struct Clipboard {
    remote: bool,
    terminal: Support,
    /// A Wayland session, where `wl-copy` is tried first.
    #[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
    wayland: bool,
    /// The system clipboard, opened at the first copy, if it could be.
    system: Option<arboard::Clipboard>,
    /// Whether opening it was tried, so a failure isn't retried at every copy.
    opened: bool,
}

impl Clipboard {
    /// Sets up copying for this session. When copies would go through the terminal, asks the
    /// terminal whether it can set the clipboard; call it after the terminal is in raw mode and
    /// before the explorer reads input, since the answer arrives as input.
    pub fn open() -> Clipboard {
        let var = |name: &str| std::env::var_os(name);
        let remote = remote(&var);
        let terminal = if remote || !has_display(&var) {
            ask_terminal(&var)
        } else {
            Support::Unknown
        };
        Clipboard {
            remote,
            terminal,
            wayland: set(&var, "WAYLAND_DISPLAY"),
            system: None,
            opened: false,
        }
    }

    /// Copies `text`, by the first route that works.
    pub fn copy(&mut self, text: &str) -> Route {
        if !self.remote && self.copy_system(text) {
            return Route::System;
        }
        // A terminal that doesn't know the sequence ignores it, so a failed write is the only
        // error, and the explorer's next redraw reports that one.
        let _ = write_terminal(text);
        match self.terminal {
            Support::Yes => Route::Terminal,
            Support::Unknown => Route::Unconfirmed,
        }
    }

    /// Puts `text` on the system clipboard. True if it took it.
    fn copy_system(&mut self, text: &str) -> bool {
        #[cfg(all(unix, not(target_os = "macos")))]
        if self.wayland && wayland::copy(text) {
            return true;
        }
        if !self.opened {
            self.opened = true;
            self.system = arboard::Clipboard::new().ok();
        }
        self.system
            .as_mut()
            .is_some_and(|clipboard| clipboard.set_text(text).is_ok())
    }
}

/// Whether the variable is set to something.
pub(crate) fn set(var: &impl Fn(&str) -> Option<OsString>, name: &str) -> bool {
    var(name).is_some_and(|v| !v.is_empty())
}

/// Whether tmdu runs in an SSH session, where the system clipboard would be the remote
/// computer's instead of the user's.
pub(crate) fn remote(var: &impl Fn(&str) -> Option<OsString>) -> bool {
    ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"]
        .iter()
        .any(|name| set(var, name))
}

/// Whether a system clipboard is expected: always on Windows and macOS, and with an X11 or
/// Wayland display elsewhere.
pub(crate) fn has_display(var: &impl Fn(&str) -> Option<OsString>) -> bool {
    cfg!(any(windows, target_os = "macos")) || set(var, "DISPLAY") || set(var, "WAYLAND_DISPLAY")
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

// Asking the terminal (D-075). Only Linux and macOS ask, but the replies are parsed and tested on
// every platform.

/// The question for the terminal: its `Ms` capability (XTGETTCAP), then its primary device
/// attributes (DA1). Every terminal answers DA1, and answers in order, so the DA1 reply marks
/// the end of the answers. Terminal.app prints DCS requests it doesn't know, so it is only asked
/// for DA1.
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
fn query(var: &impl Fn(&str) -> Option<OsString>) -> Vec<u8> {
    let mut query = Vec::new();
    if var("TERM_PROGRAM").is_none_or(|p| p != "Apple_Terminal") {
        query.extend_from_slice(b"\x1bP+q4d73\x1b\\");
    }
    query.extend_from_slice(b"\x1b[c");
    query
}

/// What the terminal's replies say, once the DA1 reply has arrived; `None` before then.
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
fn support(replies: &[u8]) -> Option<Support> {
    let attributes = device_attributes(replies)?;
    let listed = attributes.split(|&b| b == b';').any(|p| p == b"52");
    let capability = capability_ms(replies).is_some_and(|seq| {
        [&b"\x1b]52"[..], b"\\E]52", b"\\e]52"]
            .iter()
            .any(|start| seq.starts_with(start))
    });
    Some(if listed || capability {
        Support::Yes
    } else {
        Support::Unknown
    })
}

/// The parameters of the DA1 reply, `ESC [ ? <digits and ;> c`.
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
fn device_attributes(bytes: &[u8]) -> Option<&[u8]> {
    let mut rest = bytes;
    while let Some(at) = find(rest, b"\x1b[?") {
        let after = &rest[at + 3..];
        let n = after
            .iter()
            .take_while(|&&b| b.is_ascii_digit() || b == b';')
            .count();
        if after.get(n) == Some(&b'c') {
            return Some(&after[..n]);
        }
        rest = after;
    }
    None
}

/// The value of a found `Ms` capability, `ESC P 1 + r 4d73 = <hex> ESC \`, decoded.
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
fn capability_ms(bytes: &[u8]) -> Option<Vec<u8>> {
    let start = find(bytes, b"\x1bP1+r")? + 5;
    let body = &bytes[start..];
    let body = &body[..find(body, b"\x1b\\")?];
    let eq = body.iter().position(|&b| b == b'=')?;
    if !body[..eq].eq_ignore_ascii_case(b"4d73") {
        return None;
    }
    let hex = &body[eq + 1..];
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    hex.chunks(2)
        .map(|pair| {
            let s = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(s, 16).ok()
        })
        .collect()
}

#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Asks the terminal whether it can set the clipboard.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn ask_terminal(var: &impl Fn(&str) -> Option<OsString>) -> Support {
    tty::exchange(&query(var), support)
        .ok()
        .flatten()
        .unwrap_or(Support::Unknown)
}

/// Elsewhere the terminal isn't asked: copies through it are unconfirmed.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn ask_terminal(_var: &impl Fn(&str) -> Option<OsString>) -> Support {
    Support::Unknown
}

/// Asking the terminal a question and reading its answer, with a time limit.
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod tty {
    use std::fs::OpenOptions;
    use std::io::{self, Read, Write};
    use std::time::{Duration, Instant};

    use rustix::termios::{self, OptionalActions, SpecialCodeIndex};

    /// The longest wait for the answer. Every terminal answers DA1, so this is reached only by a
    /// terminal that doesn't, or over a very slow connection; the answer usually ends it at once.
    const TIMEOUT: Duration = Duration::from_secs(1);

    /// Writes `query` to the terminal and reads until `done` makes sense of what came back, or
    /// the time runs out. Reads wake every tenth of a second (VMIN 0, VTIME 1) rather than
    /// waiting with poll, which macOS doesn't offer for terminals. Input that isn't the answer,
    /// such as a key pressed meanwhile, is dropped.
    pub fn exchange<T>(query: &[u8], done: impl Fn(&[u8]) -> Option<T>) -> io::Result<Option<T>> {
        let mut tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
        let saved = termios::tcgetattr(&tty)?;
        let mut timed = saved.clone();
        timed.special_codes[SpecialCodeIndex::VMIN] = 0;
        timed.special_codes[SpecialCodeIndex::VTIME] = 1;
        termios::tcsetattr(&tty, OptionalActions::Now, &timed)?;
        let result = (|| {
            tty.write_all(query)?;
            tty.flush()?;
            let deadline = Instant::now() + TIMEOUT;
            let mut replies = Vec::new();
            let mut buf = [0; 256];
            while Instant::now() < deadline {
                let n = match tty.read(&mut buf) {
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => 0,
                    Err(e) => return Err(e),
                };
                replies.extend_from_slice(&buf[..n]);
                if let Some(answer) = done(&replies) {
                    return Ok(Some(answer));
                }
            }
            Ok(None)
        })();
        termios::tcsetattr(&tty, OptionalActions::Now, &saved)?;
        result
    }
}

/// Wayland's clipboard, through the `wl-copy` tool.
#[cfg(all(unix, not(target_os = "macos")))]
mod wayland {
    use std::io::Write;
    use std::path::Path;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    /// A tool that hasn't finished by then is stopped, and the next route is tried.
    const TIMEOUT: Duration = Duration::from_secs(2);

    /// Gives `text` to `wl-copy`, found on `PATH`. True if it took it.
    pub fn copy(text: &str) -> bool {
        run(Path::new("wl-copy"), text.as_bytes())
    }

    /// Runs a tool with `input` on its standard input and nothing else connected, so it can't
    /// write over the explorer. True if it took the input: it ran, read it all, and exited
    /// cleanly.
    pub fn run(program: &Path, input: &[u8]) -> bool {
        let Ok(mut child) = Command::new(program)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return false;
        };
        // Dropping the pipe after writing ends the tool's input.
        let wrote = child
            .stdin
            .take()
            .is_some_and(|mut stdin| stdin.write_all(input).is_ok());
        let deadline = Instant::now() + TIMEOUT;
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return wrote && status.success(),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
            }
        }
    }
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

    #[test]
    fn a_display_means_a_system_clipboard() {
        let desktop = cfg!(any(windows, target_os = "macos"));
        assert_eq!(has_display(&env(&[])), desktop);
        assert!(has_display(&env(&[("DISPLAY", ":0")])));
        assert!(has_display(&env(&[("WAYLAND_DISPLAY", "wayland-0")])));
    }

    #[test]
    fn terminal_app_is_asked_only_for_device_attributes() {
        assert_eq!(query(&env(&[])), b"\x1bP+q4d73\x1b\\\x1b[c");
        assert_eq!(
            query(&env(&[("TERM_PROGRAM", "Apple_Terminal")])),
            b"\x1b[c"
        );
    }

    /// Replies of the shapes terminals send, and the answer each gives.
    #[test]
    fn replies_say_whether_the_terminal_copies() {
        // No DA1 reply yet: keep reading.
        assert_eq!(support(b""), None);
        assert_eq!(support(b"\x1bP0+r4d73\x1b\\"), None);
        assert_eq!(support(b"\x1b[?62;22"), None);
        // DA1 that lists 52.
        assert_eq!(
            support(b"\x1b[?61;6;7;14;21;22;23;24;28;32;42;52c"),
            Some(Support::Yes)
        );
        // DA1 without 52 and no capability.
        assert_eq!(support(b"\x1b[?65;1;9c"), Some(Support::Unknown));
        assert_eq!(support(b"\x1b[?1;2c"), Some(Support::Unknown));
        // Ms not found, then DA1 without 52.
        assert_eq!(
            support(b"\x1bP0+r4d73\x1b\\\x1b[?62;22c"),
            Some(Support::Unknown)
        );
        // Ms found as OSC 52 (terminfo text), then DA1 without 52.
        let ms: String = "\\E]52;%p1%s;%p2%s\\007"
            .bytes()
            .flat_map(|b| [b >> 4, b & 15])
            .map(|n| char::from_digit(u32::from(n), 16).unwrap())
            .collect();
        let reply = format!("\x1bP1+r4D73={ms}\x1b\\\x1b[?62;c");
        assert_eq!(support(reply.as_bytes()), Some(Support::Yes));
        // Ms found but some other sequence.
        let reply = "\x1bP1+r4d73=1b5d3939\x1b\\\x1b[?62;c";
        assert_eq!(support(reply.as_bytes()), Some(Support::Unknown));
        // A key pressed meanwhile, and a sequence that only starts like DA1, are skipped.
        assert_eq!(support(b"q\x1b[?5;2x\x1b[?64;52;4c"), Some(Support::Yes));
    }

    /// A tool that runs and exits cleanly took the text; one that is missing, fails, or doesn't
    /// read it did not.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn tools_succeed_only_when_they_exit_cleanly() {
        use std::path::Path;
        assert!(wayland::run(Path::new("cat"), b"/a"));
        assert!(!wayland::run(Path::new("false"), b"/a"));
        assert!(!wayland::run(
            Path::new("/nonexistent/tmdu-clipboard-tool"),
            b"/a"
        ));
    }
}
