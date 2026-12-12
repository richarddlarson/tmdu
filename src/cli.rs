//! Command-line definitions (spec 11 §1). The names, defaults, and help text here are the user-facing
//! contract: change them only together with spec 11.

use std::num::{NonZeroU32, NonZeroUsize};
use std::path::PathBuf;

use clap::{ArgAction, Parser, ValueEnum};

/// The `--version` line: version, target, and the backend `--backend auto` picks (spec 11 §1).
#[cfg(target_os = "linux")]
pub const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("TMDU_TARGET"),
    ", linux backend)"
);
/// The `--version` line (spec 11 §1). Must name `scan::AUTO_BACKEND`.
#[cfg(windows)]
pub const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("TMDU_TARGET"),
    ", windows backend)"
);
/// The `--version` line (spec 11 §1). Must name `scan::AUTO_BACKEND`.
#[cfg(target_os = "macos")]
pub const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("TMDU_TARGET"),
    ", macos backend)"
);
/// The `--version` line (spec 11 §1). Must name `scan::AUTO_BACKEND`.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("TMDU_TARGET"),
    ", portable backend)"
);

const LONG_ABOUT: &str = "\
TreeMap Disk Usage: shows what takes up the space in a folder as a cushion-shaded treemap drawn in
the terminal, either as one printed picture or as an interactive explorer.";

/// The explorer's keys and mouse actions, shown by `--help` and by the `?` overlay (spec 11 §5).
macro_rules! keys_help {
    () => {
        "\
Keys in the explorer:
  ↑ k / ↓ j           previous / next item
  PgUp / PgDn         up / down a page
  Home g / End G      first / last item
  Enter → l           open the selected folder
  Backspace ← h u     back to the parent folder
  s                   shaded ⇄ boxes
  + = / - _           more / fewer box levels (box style)
  c                   color by item ⇄ by extension (shaded style)
  a                   disk usage ⇄ apparent size
  v Tab               map and list / map only / list only
  y                   copy the full path of the item at the bottom (beta)
  o                   show that item in the file manager (beta)
  ?                   this help
  q Esc Ctrl-C        quit

Mouse in the explorer:
  move over the map   show the item under the pointer
  click               select a tile or list row
  double-click        open it
  right-click         back
  wheel               previous / next item"
    };
}

/// The key and mouse tables, as text lines.
pub const KEYS_HELP: &str = keys_help!();

/// Why macOS privacy protection blocks some folders and how to allow them, shown by `--help` and
/// by the explorer's overlay when such a folder is opened (spec 08 §3, D-060).
macro_rules! privacy_help {
    // Written out without a leading `\`, which would drop the first line's indentation. Lines stay
    // within 74 columns, so the overlay shows them unwrapped on an 80-column terminal.
    () => {
        "  macOS keeps some folders private: Mail, Messages, Safari, and parts of
  ~/Library, among others, and Desktop, Documents, or Downloads if access
  was declined when macOS asked. Only apps with Full Disk Access can read
  them, so tmdu could not look inside these folders. Each shows only its
  own size, marked \"privacy blocked\".

  To include them, give your terminal app Full Disk Access:
    1. Open System Settings > Privacy & Security > Full Disk Access.
    2. Turn on your terminal app, or add it with the + button.
    3. Quit and reopen the terminal app, then run tmdu again.

  tmdu never asks for this access itself."
    };
}

/// The heading of the privacy section in `--help`, which print mode points to.
pub const PRIVACY_HELP_TITLE: &str = "Privacy blocked folders";
/// The privacy section's text (D-060).
pub const PRIVACY_HELP: &str = privacy_help!();

const AFTER_LONG_HELP: &str = concat!(
    "\
Sizes:
  By default tmdu shows disk usage: the space files take on the disk, as `du` does. With
  --apparent it shows apparent sizes: the length of each file, as `ls -l` does. Sparse,
  compressed, and very small files make the two differ.

Hard links and shared blocks:
  A file with several hard links is counted once, where the scan first meets it; its other
  names appear with size 0. Blocks shared between different files (APFS clones, btrfs and XFS
  reflinks, ReFS block cloning, snapshots, deduplication) are counted for each file, so tmdu can
  show more than the disk's used space on such filesystems.

Mounts:
  The scan enters other local filesystems mounted below PATH, unless -x is given. It skips
  virtual filesystems (such as /proc), image-backed mounts (squashfs, overlay) unless
  --all-mounts is given, and network filesystems unless --network is given. Skipped mount
  points are shown as empty folders marked with the reason. The filesystem PATH itself is on is
  always scanned.

Privacy blocked folders (macOS):
",
    privacy_help!(),
    "

Copying paths (beta):
  In the explorer, y copies the full path of the item the bottom line shows: the one under
  the pointer, else the selected one. tmdu puts it on the system clipboard itself (on Linux,
  the X11 clipboard; in a Wayland session wl-copy is tried first). On Linux the copied path
  stays after tmdu quits only if a clipboard manager runs, as it does on most desktops.
  Over SSH, or without a display, tmdu asks the terminal to copy it instead (the OSC 52
  sequence): 'copied through the terminal' when the terminal said it can, 'sent to the
  terminal (may be ignored)' when it didn't say. Copying is new and may not work everywhere
  yet: please report what you find.

Showing in the file manager (beta):
  In the explorer, o opens the folder of the item the bottom line shows in Explorer, Finder,
  or the desktop's file manager, with the item selected. tmdu never opens the item itself, so
  a program is shown, not started. On Linux the file manager is asked over D-Bus (dbus-send);
  if none answers, its folder is opened with xdg-open, without the selection. Not over SSH,
  without a display, or when tmdu runs as root on Linux or macOS.

Windows:
  Run tmdu from an elevated terminal (Run as administrator) to include folders that only
  administrators can list. tmdu never asks for elevation itself.

",
    keys_help!()
);

/// The command line.
#[derive(Debug, Parser)]
#[command(
    name = "tmdu",
    version = VERSION,
    about = "TreeMap Disk Usage: see what takes up the space, as a treemap in the terminal",
    long_about = LONG_ABOUT,
    after_long_help = AFTER_LONG_HELP,
    max_term_width = 100,
    disable_help_flag = true,
    disable_version_flag = true,
    hide_possible_values = true
)]
#[allow(clippy::struct_excessive_bools)] // A command line is a list of switches.
pub struct Cli {
    /// folder to scan (default: the current folder)
    #[arg(value_name = "PATH")]
    pub path: Option<PathBuf>,

    /// print one picture and exit (automatic when output is not a terminal)
    #[arg(short, long, help_heading = "Mode", conflicts_with = "json")]
    pub print: bool,

    /// write the scan as JSON to FILE (standard output if FILE is - or omitted)
    // `=` is required so that in `tmdu --json PATH` the PATH is the folder to scan (D-036).
    #[arg(
        long,
        value_name = "FILE",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "-",
        help_heading = "Mode"
    )]
    pub json: Option<PathBuf>,

    /// in JSON, leave out children below depth N (totals are kept)
    #[arg(long, value_name = "N", requires = "json", help_heading = "Mode")]
    pub json_depth: Option<u32>,

    /// auto | shaded | boxes | list
    #[arg(short, long, value_enum, default_value_t = Style::Auto, help_heading = "Display")]
    pub style: Style,

    /// top | ext
    #[arg(short = 'c', long, value_enum, value_name = "MODE", default_value_t = ColorBy::Top, help_heading = "Display")]
    pub color_by: ColorBy,

    /// auto | always | never
    #[arg(long, value_enum, value_name = "WHEN", default_value_t = ColorWhen::Auto, help_heading = "Display")]
    pub color: ColorWhen,

    /// auto | truecolor | 256
    #[arg(long, value_enum, value_name = "DEPTH", default_value_t = ColorDepth::Auto, help_heading = "Display")]
    pub color_depth: ColorDepth,

    /// nesting levels in the box style, 1–6
    #[arg(
        long,
        value_name = "N",
        default_value_t = 1,
        value_parser = clap::value_parser!(u8).range(1..=6),
        help_heading = "Display"
    )]
    pub box_depth: u8,

    /// nesting levels drawn in the shaded style [default: all]
    #[arg(short, long, value_name = "N", help_heading = "Display")]
    pub depth: Option<NonZeroU32>,

    /// decimal units (kB, MB, GB) instead of KiB, MiB, GiB
    #[arg(long, help_heading = "Display")]
    pub si: bool,

    /// print mode: width [default: terminal width, or 100]
    #[arg(
        short = 'W',
        long,
        value_name = "COLS",
        value_parser = clap::value_parser!(u16).range(20..=1000),
        help_heading = "Display"
    )]
    pub width: Option<u16>,

    /// print mode: map height [default: fits the terminal, or 24]
    #[arg(
        short = 'H',
        long,
        value_name = "ROWS",
        value_parser = clap::value_parser!(u16).range(2..=1000),
        help_heading = "Display"
    )]
    pub height: Option<u16>,

    /// print mode: rows in the list
    #[arg(
        short = 'n',
        long,
        value_name = "N",
        default_value_t = 12,
        help_heading = "Display"
    )]
    pub top: usize,

    /// apparent sizes instead of disk usage
    #[arg(long, help_heading = "Scanning")]
    pub apparent: bool,

    /// stay on the starting filesystem
    #[arg(short = 'x', long, help_heading = "Scanning")]
    pub one_file_system: bool,

    /// also scan network filesystems met below PATH
    #[arg(long, help_heading = "Scanning")]
    pub network: bool,

    /// also scan image-backed mounts (squashfs, overlay)
    #[arg(long, help_heading = "Scanning")]
    pub all_mounts: bool,

    /// worker threads [default: logical CPUs, at most 32]
    #[arg(short = 'j', long, value_name = "N", help_heading = "Scanning")]
    pub threads: Option<NonZeroUsize>,

    /// auto | portable
    #[arg(long, value_enum, default_value_t = BackendChoice::Auto, help_heading = "Scanning")]
    pub backend: BackendChoice,

    /// show third-party licenses and exit
    #[arg(long, help_heading = "Other")]
    pub credits: bool,

    /// show help (--help shows more than -h)
    #[arg(short = 'h', long, action = ArgAction::Help, help_heading = "Other")]
    help: (),

    /// show the version, target, and backend
    #[arg(short = 'V', long, action = ArgAction::Version, help_heading = "Other")]
    version: (),
}

/// `--style` (spec 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Style {
    /// shaded with color, boxes without
    Auto,
    /// cushion-shaded rectangles
    Shaded,
    /// rectangles drawn with box-drawing lines
    Boxes,
    /// a bar list, no map
    List,
}

/// `--color-by` (spec 10 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorBy {
    /// one color per top-level item
    Top,
    /// one color per file extension
    Ext,
}

/// `--color`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorWhen {
    /// color when the output is a terminal (and the environment allows it)
    Auto,
    /// always color
    Always,
    /// never color
    Never,
}

/// `--color-depth` (spec 12 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorDepth {
    /// detect from the environment
    Auto,
    /// 24-bit color
    Truecolor,
    /// the 256-color palette
    #[value(name = "256")]
    Ansi256,
}

/// `--backend` (D-012).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum BackendChoice {
    /// the fastest scanner for this platform
    Auto,
    /// the portable scanner (standard library only)
    Portable,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn definitions_are_consistent() {
        Cli::command().debug_assert();
    }

    /// Print mode points to this section by its heading, and the explorer's overlay shows the
    /// same text unwrapped on an 80-column terminal (D-060).
    #[test]
    fn the_privacy_section_is_where_print_mode_points() {
        assert!(
            AFTER_LONG_HELP.contains(&format!("\n{PRIVACY_HELP_TITLE} (macOS):\n{PRIVACY_HELP}"))
        );
        assert!(PRIVACY_HELP.lines().all(|line| line.chars().count() <= 74));
    }

    #[test]
    fn json_without_file_means_standard_output() {
        let cli = Cli::try_parse_from(["tmdu", "--json"]).unwrap();
        assert_eq!(cli.json, Some(PathBuf::from("-")));
    }

    #[test]
    fn json_file_needs_an_equals_sign() {
        let cli = Cli::try_parse_from(["tmdu", "--json", "scan-me"]).unwrap();
        assert_eq!(cli.json, Some(PathBuf::from("-")));
        assert_eq!(cli.path, Some(PathBuf::from("scan-me")));
        let cli = Cli::try_parse_from(["tmdu", "--json=out.json", "scan-me"]).unwrap();
        assert_eq!(cli.json, Some(PathBuf::from("out.json")));
    }

    #[test]
    fn json_and_print_conflict() {
        assert!(Cli::try_parse_from(["tmdu", "--json", "--print"]).is_err());
    }

    #[test]
    fn box_depth_is_limited_to_six() {
        assert!(Cli::try_parse_from(["tmdu", "--box-depth", "7"]).is_err());
        assert!(Cli::try_parse_from(["tmdu", "--box-depth", "0"]).is_err());
    }

    #[test]
    fn version_names_target_and_backend() {
        assert!(VERSION.starts_with(env!("CARGO_PKG_VERSION")));
        assert!(VERSION.contains(env!("TMDU_TARGET")));
        assert!(VERSION.contains(&format!("{} backend", crate::scan::AUTO_BACKEND)));
    }
}
