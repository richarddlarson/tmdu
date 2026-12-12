//! Showing an item in the system's file manager: its folder opens with the item selected, as
//! Windows' "Open file location" does (spec 12 §8, D-079). Beta (D-079).
//!
//! tmdu never opens the item itself, so nothing is run through its file type: a program is shown,
//! never started. The file manager is asked through the system's own tool: `explorer.exe` on
//! Windows, `open -R` on macOS, and on Linux the file managers' D-Bus interface
//! (`org.freedesktop.FileManager1.ShowItems`, through `dbus-send`), else `xdg-open` on the item's
//! folder. Each runs without a shell, with nothing connected to its input or output.

use std::ffi::OsString;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::term::clipboard::{has_display, remote};

/// How the item was shown, for the status line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// Windows Explorer was asked to select it. Explorer's exit code says nothing (it is 1 even
    /// when it worked), so this is never confirmed.
    Explorer,
    /// Finder revealed it.
    Finder,
    /// A file manager selected it, through D-Bus.
    FileManager,
    /// Only its folder was opened (no file manager answered on D-Bus).
    Folder,
}

impl Shown {
    /// The status line's words before the path.
    pub fn label(self) -> &'static str {
        match self {
            Shown::Explorer => "showing in Explorer: ",
            Shown::Finder => "showing in Finder: ",
            Shown::FileManager => "showing in the file manager: ",
            Shown::Folder => "showing its folder: ",
        }
    }
}

/// Said when the file manager couldn't be asked, or said no.
pub const FAILED: &str = "can't show: the file manager didn't open";

/// Showing items, for the explorer's lifetime. Whether it can is decided once, at the start.
pub struct Revealer {
    /// Why items can't be shown in this session, if they can't.
    refusal: Option<&'static str>,
}

impl Revealer {
    pub fn open() -> Revealer {
        Revealer {
            refusal: refusal(&|name| std::env::var_os(name), running_as_root()),
        }
    }

    /// Shows `path`, an absolute path below the scan root, in the file manager. The error is the
    /// status line's message.
    pub fn show(&self, path: &Path) -> Result<Shown, &'static str> {
        match self.refusal {
            Some(why) => Err(why),
            None => launch(path),
        }
    }
}

/// Why items can't be shown in this session: over SSH the item is on the other computer, without
/// a display there is no file manager to show it in, and as root the file manager would run with
/// root's rights (D-079). `None` when they can.
fn refusal(var: &impl Fn(&str) -> Option<OsString>, root: bool) -> Option<&'static str> {
    if remote(var) {
        Some("can't show over SSH: the item is on the other computer")
    } else if !has_display(var) {
        Some("can't show: no display")
    } else if root {
        Some("can't show: tmdu is running as root")
    } else {
        None
    }
}

/// Whether tmdu runs as root. On Windows an elevated tmdu may show items: Explorer opens the
/// window in the user's own, unelevated session.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn running_as_root() -> bool {
    rustix::process::geteuid().is_root()
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn running_as_root() -> bool {
    false
}

/// The longest wait for a tool that is expected to finish quickly. `dbus-send` is given a little
/// more than its own reply limit.
#[cfg_attr(windows, allow(dead_code))]
const QUICK: Duration = Duration::from_secs(2);
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
const DBUS_REPLY_MS: u32 = 5000;

#[cfg(windows)]
fn launch(path: &Path) -> Result<Shown, &'static str> {
    use std::os::windows::process::CommandExt;
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| OsString::from(r"C:\Windows"));
    let explorer = Path::new(&windows).join("explorer.exe");
    // Explorer reads its own command line, so the argument is passed as written.
    let mut command = Command::new(explorer);
    command.raw_arg(select_arg(path));
    quiet(&mut command)
        .spawn()
        .map(|_| Shown::Explorer)
        .map_err(|_| FAILED)
}

#[cfg(target_os = "macos")]
fn launch(path: &Path) -> Result<Shown, &'static str> {
    let mut command = Command::new("/usr/bin/open");
    command.arg("-R").arg(path);
    match run(&mut command, QUICK, Limit::Leave) {
        Ended::Succeeded | Ended::Running => Ok(Shown::Finder),
        Ended::Failed => Err(FAILED),
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn launch(path: &Path) -> Result<Shown, &'static str> {
    use std::os::unix::ffi::OsStrExt;
    let uri = file_uri(path.as_os_str().as_bytes());
    let mut command = Command::new("dbus-send");
    command.args(dbus_args(&uri));
    if run(
        &mut command,
        Duration::from_millis(u64::from(DBUS_REPLY_MS)) + QUICK,
        Limit::Stop,
    ) == Ended::Succeeded
    {
        return Ok(Shown::FileManager);
    }
    // No file manager answered: open the folder the item is in, without selecting it. xdg-open
    // may be the file manager itself by the time the limit is reached, so it is left running.
    let folder = path.parent().unwrap_or(path);
    let mut command = Command::new("xdg-open");
    command.arg(folder);
    match run(&mut command, QUICK, Limit::Leave) {
        Ended::Succeeded | Ended::Running => Ok(Shown::Folder),
        Ended::Failed => Err(FAILED),
    }
}

#[cfg(not(any(windows, unix)))]
fn launch(_path: &Path) -> Result<Shown, &'static str> {
    Err(FAILED)
}

/// Explorer's argument that selects `path` in its folder: `/select,"<path>"`. The quotes keep a
/// comma in the path from ending it; Windows paths can't contain `"`.
#[cfg_attr(not(windows), allow(dead_code))]
fn select_arg(path: &Path) -> OsString {
    let mut arg = OsString::from("/select,\"");
    arg.push(path.as_os_str());
    arg.push("\"");
    arg
}

/// `dbus-send`'s arguments to call `ShowItems` with one URI and no startup id, waiting for the
/// reply so its exit code says whether a file manager took it.
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn dbus_args(uri: &str) -> Vec<String> {
    vec![
        "--session".into(),
        "--print-reply".into(),
        format!("--reply-timeout={DBUS_REPLY_MS}"),
        "--dest=org.freedesktop.FileManager1".into(),
        "--type=method_call".into(),
        "/org/freedesktop/FileManager1".into(),
        "org.freedesktop.FileManager1.ShowItems".into(),
        format!("array:string:{uri}"),
        "string:".into(),
    ]
}

/// A `file://` URI for an absolute path given as bytes: every byte but the unreserved ones and
/// `/` is percent-encoded (RFC 3986), so a name in any encoding comes through, and the URI holds
/// no comma, which `dbus-send` would take as the end of an array element.
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn file_uri(path: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut uri = String::from("file://");
    for &b in path {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'/') {
            uri.push(char::from(b));
        } else {
            uri.push('%');
            uri.push(char::from(HEX[usize::from(b >> 4)]));
            uri.push(char::from(HEX[usize::from(b & 15)]));
        }
    }
    uri
}

/// Nothing connected to the tool's input or output, so it can't read keys meant for tmdu or
/// write over the explorer.
fn quiet(command: &mut Command) -> &mut Command {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
}

/// How a tool run with a time limit ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(windows, allow(dead_code))]
enum Ended {
    Succeeded,
    /// It couldn't start, exited with an error, or was stopped at the limit.
    Failed,
    /// It was still running at the limit and was left running.
    Running,
}

/// What happens to a tool still running at the limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
enum Limit {
    /// Stopped: it is a client that should have answered by then.
    Stop,
    /// Left running, waited for on another thread so it doesn't linger as a zombie.
    Leave,
}

/// Runs `command` quietly for at most `limit`.
#[cfg_attr(windows, allow(dead_code))]
fn run(command: &mut Command, limit: Duration, at_limit: Limit) -> Ended {
    let Ok(mut child) = quiet(command).spawn() else {
        return Ended::Failed;
    };
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ended::Succeeded,
            Ok(Some(_)) => return Ended::Failed,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            Ok(None) if at_limit == Limit::Leave => {
                reap_later(child);
                return Ended::Running;
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Ended::Failed;
            }
        }
    }
}

#[cfg_attr(windows, allow(dead_code))]
fn reap_later(mut child: Child) {
    std::thread::spawn(move || {
        let _ = child.wait();
    });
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
    fn items_are_shown_only_on_the_users_own_desktop() {
        let desktop = env(&[("DISPLAY", ":0")]);
        assert_eq!(refusal(&desktop, false), None);
        assert_eq!(
            refusal(&desktop, true),
            Some("can't show: tmdu is running as root")
        );
        let ssh = env(&[("DISPLAY", ":0"), ("SSH_TTY", "/dev/pts/3")]);
        assert_eq!(
            refusal(&ssh, false),
            Some("can't show over SSH: the item is on the other computer")
        );
        let wayland = env(&[("WAYLAND_DISPLAY", "wayland-0")]);
        assert_eq!(refusal(&wayland, false), None);
        // Windows and macOS always have a desktop; elsewhere one needs a display.
        let none = refusal(&env(&[]), false);
        if cfg!(any(windows, target_os = "macos")) {
            assert_eq!(none, None);
        } else {
            assert_eq!(none, Some("can't show: no display"));
        }
    }

    #[test]
    fn explorer_selects_the_quoted_path() {
        assert_eq!(
            select_arg(Path::new(r"C:\Users\a,b\Report 1.pdf")),
            OsString::from(r#"/select,"C:\Users\a,b\Report 1.pdf""#)
        );
    }

    #[test]
    fn uris_encode_everything_but_unreserved_bytes() {
        assert_eq!(
            file_uri(b"/home/rich/a_b-c.d~"),
            "file:///home/rich/a_b-c.d~"
        );
        assert_eq!(
            file_uri("/home/a b/c,d%é".as_bytes()),
            "file:///home/a%20b/c%2Cd%25%C3%A9"
        );
        // Bytes that aren't UTF-8, and control characters, come through encoded.
        assert_eq!(file_uri(b"/x/\xff\n"), "file:///x/%FF%0A");
    }

    #[test]
    fn dbus_send_calls_show_items_with_one_uri() {
        let args = dbus_args("file:///home/a%2Cb");
        assert_eq!(
            args,
            [
                "--session",
                "--print-reply",
                "--reply-timeout=5000",
                "--dest=org.freedesktop.FileManager1",
                "--type=method_call",
                "/org/freedesktop/FileManager1",
                "org.freedesktop.FileManager1.ShowItems",
                "array:string:file:///home/a%2Cb",
                "string:",
            ]
        );
    }

    /// A tool that exits cleanly succeeded; one that is missing or fails did not; one still
    /// running at the limit is stopped or left, as asked.
    #[cfg(unix)]
    #[test]
    fn tools_are_judged_by_how_they_end() {
        let limit = Duration::from_millis(200);
        assert_eq!(
            run(&mut Command::new("true"), limit, Limit::Stop),
            Ended::Succeeded
        );
        assert_eq!(
            run(&mut Command::new("false"), limit, Limit::Stop),
            Ended::Failed
        );
        assert_eq!(
            run(
                &mut Command::new("/nonexistent/tmdu-tool"),
                limit,
                Limit::Stop
            ),
            Ended::Failed
        );
        let mut sleep = Command::new("sleep");
        sleep.arg("5");
        assert_eq!(run(&mut sleep, limit, Limit::Stop), Ended::Failed);
        let mut sleep = Command::new("sleep");
        sleep.arg("1");
        assert_eq!(run(&mut sleep, limit, Limit::Leave), Ended::Running);
    }
}
