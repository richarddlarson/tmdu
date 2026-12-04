//! Color depth and size detection (spec 12 §2).

use crate::cli::{ColorDepth, ColorWhen};
use crate::render::frame::Depth;

/// The environment variables that inform color detection.
#[derive(Debug, Clone, Default)]
pub struct ColorEnv {
    pub no_color: bool,
    pub colorterm: Option<String>,
    pub term: Option<String>,
    pub term_program: Option<String>,
    pub wt_session: bool,
}

impl ColorEnv {
    /// Reads the process environment.
    pub fn from_env() -> ColorEnv {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        ColorEnv {
            no_color: var("NO_COLOR").is_some(),
            colorterm: var("COLORTERM"),
            term: var("TERM"),
            term_program: var("TERM_PROGRAM"),
            wt_session: var("WT_SESSION").is_some(),
        }
    }
}

/// Picks the color depth (spec 12 §2); the first rule that applies wins. `is_terminal` is whether
/// the output is a terminal. `windows_vt` is, on Windows with a terminal, whether
/// virtual-terminal processing could be enabled; `None` elsewhere.
pub fn color_depth(
    when: ColorWhen,
    depth: ColorDepth,
    is_terminal: bool,
    env: &ColorEnv,
    windows_vt: Option<bool>,
) -> Depth {
    // 1. Never, or NO_COLOR unless always.
    if when == ColorWhen::Never || (env.no_color && when != ColorWhen::Always) {
        return Depth::None;
    }
    // 2. Auto and not a terminal.
    if when == ColorWhen::Auto && !is_terminal {
        return Depth::None;
    }
    // A console that can't interpret escape sequences gets none, unless forced (spec 12 §5).
    if windows_vt == Some(false) && when == ColorWhen::Auto {
        return Depth::None;
    }
    match depth {
        ColorDepth::Truecolor => return Depth::TrueColor,
        ColorDepth::Ansi256 => return Depth::Ansi256,
        ColorDepth::Auto => {}
    }
    let term = env.term.as_deref().unwrap_or("");
    let program = env.term_program.as_deref().unwrap_or("");
    // 3. COLORTERM.
    if matches!(env.colorterm.as_deref(), Some("truecolor" | "24bit")) {
        return Depth::TrueColor;
    }
    // 4. Terminals known to have 24-bit color.
    if term.ends_with("-direct")
        || matches!(program, "iTerm.app" | "WezTerm" | "ghostty" | "vscode")
        || env.wt_session
        || matches!(term, "xterm-kitty" | "alacritty")
    {
        return Depth::TrueColor;
    }
    // 5. macOS Terminal.app.
    if program == "Apple_Terminal" {
        return Depth::Ansi256;
    }
    // 6. The Windows console with virtual-terminal processing.
    if windows_vt == Some(true) {
        return Depth::TrueColor;
    }
    // 7. and 8.
    if term.contains("256color") {
        return Depth::Ansi256;
    }
    if term == "dumb" && when == ColorWhen::Auto {
        return Depth::None;
    }
    Depth::Ansi256
}

/// The terminal's size in columns and rows, if standard output is a terminal that reports it.
pub fn terminal_size() -> Option<(u16, u16)> {
    crossterm::terminal::size()
        .ok()
        .filter(|&(w, h)| w > 0 && h > 0)
}

/// On Windows, enables virtual-terminal processing on the console and reports whether that
/// worked; `None` on other platforms (spec 12 §5).
pub fn windows_vt() -> Option<bool> {
    #[cfg(windows)]
    {
        Some(crossterm::ansi_support::supports_ansi())
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(term: &str) -> ColorEnv {
        ColorEnv {
            term: (!term.is_empty()).then(|| term.to_owned()),
            ..ColorEnv::default()
        }
    }

    fn auto(e: &ColorEnv) -> Depth {
        color_depth(ColorWhen::Auto, ColorDepth::Auto, true, e, None)
    }

    #[test]
    fn rule_1_never_and_no_color() {
        let mut e = env("xterm-256color");
        assert_eq!(
            color_depth(ColorWhen::Never, ColorDepth::Truecolor, true, &e, None),
            Depth::None
        );
        e.no_color = true;
        assert_eq!(auto(&e), Depth::None);
        assert_eq!(
            color_depth(ColorWhen::Always, ColorDepth::Auto, true, &e, None),
            Depth::Ansi256
        );
    }

    #[test]
    fn rule_2_not_a_terminal() {
        let e = ColorEnv {
            colorterm: Some("truecolor".into()),
            ..ColorEnv::default()
        };
        assert_eq!(
            color_depth(ColorWhen::Auto, ColorDepth::Auto, false, &e, None),
            Depth::None
        );
        assert_eq!(
            color_depth(ColorWhen::Always, ColorDepth::Auto, false, &e, None),
            Depth::TrueColor
        );
    }

    #[test]
    fn rule_3_colorterm() {
        for value in ["truecolor", "24bit"] {
            let e = ColorEnv {
                colorterm: Some(value.into()),
                term: Some("xterm".into()),
                ..ColorEnv::default()
            };
            assert_eq!(auto(&e), Depth::TrueColor);
        }
        let e = ColorEnv {
            colorterm: Some("yes".into()),
            ..ColorEnv::default()
        };
        assert_eq!(auto(&e), Depth::Ansi256);
    }

    #[test]
    fn rule_4_known_terminals() {
        assert_eq!(auto(&env("xterm-direct")), Depth::TrueColor);
        assert_eq!(auto(&env("xterm-kitty")), Depth::TrueColor);
        assert_eq!(auto(&env("alacritty")), Depth::TrueColor);
        for program in ["iTerm.app", "WezTerm", "ghostty", "vscode"] {
            let e = ColorEnv {
                term_program: Some(program.into()),
                ..env("xterm-256color")
            };
            assert_eq!(auto(&e), Depth::TrueColor, "{program}");
        }
        let wt = ColorEnv {
            wt_session: true,
            ..ColorEnv::default()
        };
        assert_eq!(auto(&wt), Depth::TrueColor);
    }

    #[test]
    fn rule_5_terminal_app() {
        let e = ColorEnv {
            term_program: Some("Apple_Terminal".into()),
            ..env("xterm-256color")
        };
        assert_eq!(auto(&e), Depth::Ansi256);
    }

    #[test]
    fn rule_6_windows_console() {
        let e = ColorEnv::default();
        assert_eq!(
            color_depth(ColorWhen::Auto, ColorDepth::Auto, true, &e, Some(true)),
            Depth::TrueColor
        );
        assert_eq!(
            color_depth(ColorWhen::Auto, ColorDepth::Auto, true, &e, Some(false)),
            Depth::None
        );
    }

    #[test]
    fn rules_7_and_8() {
        assert_eq!(auto(&env("screen-256color")), Depth::Ansi256);
        assert_eq!(auto(&env("xterm")), Depth::Ansi256);
        assert_eq!(auto(&env("")), Depth::Ansi256);
        assert_eq!(auto(&env("dumb")), Depth::None);
        assert_eq!(
            color_depth(
                ColorWhen::Always,
                ColorDepth::Auto,
                true,
                &env("dumb"),
                None
            ),
            Depth::Ansi256
        );
    }

    #[test]
    fn depth_flag_overrides_detection() {
        let e = ColorEnv {
            term_program: Some("Apple_Terminal".into()),
            ..ColorEnv::default()
        };
        assert_eq!(
            color_depth(ColorWhen::Auto, ColorDepth::Truecolor, true, &e, None),
            Depth::TrueColor
        );
        assert_eq!(
            color_depth(
                ColorWhen::Auto,
                ColorDepth::Ansi256,
                true,
                &env("xterm-direct"),
                None
            ),
            Depth::Ansi256
        );
    }
}
