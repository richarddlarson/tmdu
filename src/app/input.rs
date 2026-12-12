//! Keys and mouse → actions (spec 11 §4, Keys and Mouse).

use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

/// What an input event asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
    Open,
    Back,
    SwitchStyle,
    MoreDepth,
    LessDepth,
    SwitchColor,
    SwitchSize,
    CycleView,
    /// Copy the full path of the item the status line describes.
    Copy,
    /// Show the item the status line describes in the file manager.
    Reveal,
    Help,
    Quit,
    /// Any other key (closes the help overlay).
    OtherKey,
    /// The pointer moved to a cell.
    Hover {
        col: u16,
        row: u16,
    },
    /// Left click on a cell.
    Click {
        col: u16,
        row: u16,
    },
    /// Right click: back.
    RightClick,
    /// The terminal changed size.
    Resize,
}

/// Translates one terminal event. Key releases and repeats of releases (sent on Windows) and
/// events tmdu doesn't use give `None`.
pub fn action(event: &Event) -> Option<Action> {
    match event {
        Event::Key(key) => key_action(key),
        Event::Mouse(mouse) => mouse_action(*mouse),
        Event::Resize(..) => Some(Action::Resize),
        _ => None,
    }
}

fn key_action(key: &KeyEvent) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return Some(match key.code {
            KeyCode::Char('c' | 'C') => Action::Quit,
            _ => Action::OtherKey,
        });
    }
    Some(match key.code {
        KeyCode::Up | KeyCode::Char('k') => Action::Up,
        KeyCode::Down | KeyCode::Char('j') => Action::Down,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::Home | KeyCode::Char('g') => Action::First,
        KeyCode::End | KeyCode::Char('G') => Action::Last,
        KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => Action::Open,
        KeyCode::Backspace | KeyCode::Left | KeyCode::Char('h' | 'u') => Action::Back,
        KeyCode::Char('s') => Action::SwitchStyle,
        KeyCode::Char('+' | '=') => Action::MoreDepth,
        KeyCode::Char('-' | '_') => Action::LessDepth,
        KeyCode::Char('c') => Action::SwitchColor,
        KeyCode::Char('a') => Action::SwitchSize,
        KeyCode::Char('v') | KeyCode::Tab => Action::CycleView,
        KeyCode::Char('y') => Action::Copy,
        KeyCode::Char('o') => Action::Reveal,
        KeyCode::Char('?') => Action::Help,
        KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
        _ => Action::OtherKey,
    })
}

fn mouse_action(mouse: MouseEvent) -> Option<Action> {
    let (col, row) = (mouse.column, mouse.row);
    match mouse.kind {
        MouseEventKind::Moved | MouseEventKind::Drag(_) => Some(Action::Hover { col, row }),
        MouseEventKind::Down(MouseButton::Left) => Some(Action::Click { col, row }),
        MouseEventKind::Down(MouseButton::Right) => Some(Action::RightClick),
        MouseEventKind::ScrollUp => Some(Action::Up),
        MouseEventKind::ScrollDown => Some(Action::Down),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn keys() {
        let cases = [
            (KeyCode::Up, Action::Up),
            (KeyCode::Char('k'), Action::Up),
            (KeyCode::Char('j'), Action::Down),
            (KeyCode::PageDown, Action::PageDown),
            (KeyCode::Char('g'), Action::First),
            (KeyCode::Char('G'), Action::Last),
            (KeyCode::Enter, Action::Open),
            (KeyCode::Char('l'), Action::Open),
            (KeyCode::Backspace, Action::Back),
            (KeyCode::Char('u'), Action::Back),
            (KeyCode::Char('s'), Action::SwitchStyle),
            (KeyCode::Char('='), Action::MoreDepth),
            (KeyCode::Char('_'), Action::LessDepth),
            (KeyCode::Char('c'), Action::SwitchColor),
            (KeyCode::Char('a'), Action::SwitchSize),
            (KeyCode::Tab, Action::CycleView),
            (KeyCode::Char('y'), Action::Copy),
            (KeyCode::Char('o'), Action::Reveal),
            (KeyCode::Char('?'), Action::Help),
            (KeyCode::Esc, Action::Quit),
            (KeyCode::Char('x'), Action::OtherKey),
        ];
        for (code, want) in cases {
            assert_eq!(action(&key(code)), Some(want), "{code:?}");
        }
        let ctrl_c = Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert_eq!(action(&ctrl_c), Some(Action::Quit));
    }

    #[test]
    fn releases_are_ignored() {
        let mut release = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        release.kind = KeyEventKind::Release;
        assert_eq!(action(&Event::Key(release)), None);
    }

    #[test]
    fn mouse() {
        let at = |kind| {
            Event::Mouse(MouseEvent {
                kind,
                column: 3,
                row: 4,
                modifiers: KeyModifiers::NONE,
            })
        };
        assert_eq!(
            action(&at(MouseEventKind::Moved)),
            Some(Action::Hover { col: 3, row: 4 })
        );
        assert_eq!(
            action(&at(MouseEventKind::Down(MouseButton::Left))),
            Some(Action::Click { col: 3, row: 4 })
        );
        assert_eq!(
            action(&at(MouseEventKind::Down(MouseButton::Right))),
            Some(Action::RightClick)
        );
        assert_eq!(action(&at(MouseEventKind::ScrollDown)), Some(Action::Down));
        assert_eq!(action(&at(MouseEventKind::Up(MouseButton::Left))), None);
    }
}
