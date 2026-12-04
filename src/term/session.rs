//! The explorer's terminal session (spec 11 §4, 12): raw mode, the alternate screen, a hidden
//! cursor, and mouse reporting, always restored: when the session is dropped, and on panic.

use std::io::{self, Write};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;
use crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

/// Whether the terminal is currently set up, so a panic knows to restore it.
static ACTIVE: AtomicBool = AtomicBool::new(false);
static HOOK: Once = Once::new();

/// The terminal set up for the explorer. Dropping it restores the terminal.
pub struct Session {
    _private: (),
}

impl Session {
    /// Sets the terminal up. On failure whatever was already changed is undone.
    pub fn enter() -> io::Result<Session> {
        install_panic_hook();
        enable_raw_mode()?;
        ACTIVE.store(true, Ordering::SeqCst);
        let session = Session { _private: () };
        execute!(
            io::stdout(),
            EnterAlternateScreen,
            Hide,
            EnableMouseCapture,
            Clear(ClearType::All),
            MoveTo(0, 0)
        )?;
        Ok(session)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        restore();
    }
}

/// Puts the terminal back as it was: mouse reporting off, cursor shown, main screen, raw mode off.
/// Does nothing if the session isn't active, so it is safe to call twice.
pub fn restore() {
    if ACTIVE.swap(false, Ordering::SeqCst) {
        let mut out = io::stdout();
        // Leave synchronized-update mode and reset colors in case a frame was cut short.
        let _ = out.write_all(b"\x1b[?2026l\x1b[0m");
        let _ = execute!(out, DisableMouseCapture, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

/// Restores the terminal before the panic message is printed, so it can be read.
fn install_panic_hook() {
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore();
            previous(info);
        }));
    });
}
