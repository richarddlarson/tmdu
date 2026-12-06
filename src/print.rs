//! Print mode: scan, wait for completion, render one picture, exit (spec 11 §3).

use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::Path;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use crate::cli::{Cli, ColorBy, Style as CliStyle};
use crate::render::frame::{Depth, Frame, Style};
use crate::render::list::{self, Row};
use crate::render::palette::{Rgb, item_color};
use crate::render::scene::{ColorMode, PRIVACY_BLOCKED, Scene, count_text, files_text, node_path};
use crate::render::text::{format_count, truncate, truncate_left, width, wrap};
use crate::render::{boxes, shaded};
use crate::scan::tree::Tree;
use crate::scan::{self, ScanEvent, ScanOptions, StartError, Summary, display_path};
use crate::term::caps::{self, ColorEnv};

/// The map style actually drawn (`--style auto` resolved).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapStyle {
    Shaded,
    Boxes,
    List,
}

/// Everything that decides the picture.
#[derive(Debug, Clone, Copy)]
pub struct PrintOptions {
    pub width: usize,
    pub map_height: usize,
    /// Rows in the list (`-n`).
    pub top: usize,
    pub style: MapStyle,
    pub color_by: ColorMode,
    pub depth: Depth,
    pub box_depth: u8,
    /// `-d`: levels drawn in the shaded style.
    pub shaded_depth: Option<u32>,
    pub si: bool,
}

const GRAY: Rgb = Rgb(140, 140, 140);

/// Why print mode failed.
#[derive(Debug)]
pub enum PrintError {
    /// The starting folder can't be scanned (exit code 2).
    Start(StartError),
    /// Standard output can't be written.
    Output(io::Error),
}

/// `--style auto` is shaded with color and boxes without; with no color the shaded style is
/// replaced by boxes (spec 11 §1, 12 §1).
pub fn resolve_style(style: CliStyle, depth: Depth) -> MapStyle {
    match style {
        CliStyle::List => MapStyle::List,
        CliStyle::Boxes => MapStyle::Boxes,
        CliStyle::Auto | CliStyle::Shaded if depth == Depth::None => MapStyle::Boxes,
        CliStyle::Auto | CliStyle::Shaded => MapStyle::Shaded,
    }
}

/// Runs print mode for the command line.
pub fn run(cli: &Cli, root: &Path, options: ScanOptions) -> Result<(), PrintError> {
    let stdout_terminal = io::stdout().is_terminal();
    let windows_vt = if stdout_terminal {
        caps::windows_vt()
    } else {
        None
    };
    let depth = caps::color_depth(
        cli.color,
        cli.color_depth,
        stdout_terminal,
        &ColorEnv::from_env(),
        windows_vt,
    );

    let (tree, summary) = scan_with_progress(root, options).map_err(PrintError::Start)?;

    let terminal = if stdout_terminal {
        caps::terminal_size()
    } else {
        None
    };
    let width = cli
        .width
        .map(usize::from)
        .or(terminal.map(|t| usize::from(t.0)))
        .unwrap_or(100);
    let style = resolve_style(cli.style, depth);
    let color_by = match cli.color_by {
        ColorBy::Top => ColorMode::Top,
        ColorBy::Ext => ColorMode::Ext,
    };
    let scene = Scene::new(&tree, Tree::ROOT, color_by, cli.si);
    let items = match color_by {
        ColorMode::Top => tree.children(Tree::ROOT).len(),
        ColorMode::Ext => scene.exts.len(),
    };
    // The header's second line and the notes take rows too (D-060).
    let list_rows =
        cli.top.min(items) + header(&scene, &summary, width).len() + notes(&tree, width).len() - 1;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let fit = || match terminal {
        Some((_, rows)) => {
            let by_width = (width as f64 * 0.42).floor() as usize;
            usize::from(rows)
                .saturating_sub(list_rows + 4)
                .min(by_width)
                .max(8)
        }
        None => 24,
    };
    let map_height = cli.height.map_or_else(fit, usize::from);
    let opts = PrintOptions {
        width,
        map_height,
        top: cli.top,
        style,
        color_by,
        depth,
        box_depth: cli.box_depth,
        shaded_depth: cli.depth.map(std::num::NonZeroU32::get),
        si: cli.si,
    };
    let frame = compose(&scene, &summary, &opts);
    let mut out = BufWriter::new(io::stdout().lock());
    frame
        .write(&mut out, depth)
        .and_then(|()| out.flush())
        .map_err(PrintError::Output)
}

/// Scans to completion, showing a progress line on standard error when it is a terminal.
fn scan_with_progress(root: &Path, options: ScanOptions) -> Result<(Tree, Summary), StartError> {
    let (mut tree, scan) = scan::start(root, &options)?;
    let mut progress = io::stderr()
        .is_terminal()
        .then(|| Progress::new(display_path(root)));
    let mut recent: Option<u32> = None;
    loop {
        match scan.events().recv_timeout(Duration::from_millis(100)) {
            Ok(ScanEvent::Record(record)) => {
                recent = Some(record.dir);
                tree.merge(&record);
                scan.recycle(record);
            }
            Ok(ScanEvent::Finished) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if let Some(p) = progress.as_mut() {
            p.update(&tree, recent);
        }
    }
    if let Some(p) = progress.as_mut() {
        p.clear();
    }
    let summary = scan.summary();
    Ok((tree, summary))
}

/// The one-line progress indicator (spec 11 §3): `scanning… 123,456 entries  <recent path>`,
/// refreshed 10 times a second and erased at the end. It uses only carriage returns and spaces,
/// so it works on any console.
struct Progress {
    root: String,
    last: Instant,
    shown: usize,
}

impl Progress {
    fn new(root: String) -> Progress {
        Progress {
            root,
            last: Instant::now(),
            shown: 0,
        }
    }

    fn update(&mut self, tree: &Tree, recent: Option<u32>) {
        if self.last.elapsed() < Duration::from_millis(100) {
            return;
        }
        self.last = Instant::now();
        let root = tree.node(Tree::ROOT);
        let entries = u64::from(root.files()) + u64::from(root.dirs());
        let mut line = format!("scanning… {} entries", format_count(entries));
        let columns = caps::terminal_size().map_or(80, |t| usize::from(t.0));
        let space = columns.saturating_sub(width(&line) + 3);
        if let Some(node) = recent.and_then(|d| tree.dir_node(d)) {
            let path = node_path(tree, &self.root, node);
            if space > 4 {
                line.push_str("  ");
                line.push_str(&truncate_left(&path, space));
            }
        }
        let w = width(&line);
        let pad = self.shown.saturating_sub(w);
        let _ = write!(io::stderr(), "\r{line}{}", " ".repeat(pad));
        self.shown = w;
    }

    fn clear(&mut self) {
        if self.shown > 0 {
            let _ = write!(io::stderr(), "\r{}\r", " ".repeat(self.shown));
            self.shown = 0;
        }
    }
}

/// Composes the whole picture: header, map, list, and the "more" line (spec 11 §3). Pure, so it
/// can be snapshot-tested.
pub fn compose(scene: &Scene, summary: &Summary, o: &PrintOptions) -> Frame {
    let tree = scene.tree;
    let color = o.depth != Depth::None;
    let header = header(scene, summary, o.width);

    let has_content = scene.total() > 0 && scene.children(scene.folder).iter().any(|k| k.1 > 0);
    let map = match o.style {
        MapStyle::List => None,
        _ if !has_content => {
            let mut f = Frame::new(o.width, 1);
            f.put_str(0, 0, "(empty)", o.width, Style::PLAIN);
            Some(f)
        }
        MapStyle::Shaded if color => {
            Some(shaded::render(scene, o.width, o.map_height, o.shaded_depth).frame)
        }
        MapStyle::Shaded | MapStyle::Boxes => {
            Some(boxes::render(scene, o.width, o.map_height, o.box_depth, color).frame)
        }
    };

    let (rows, more): (Vec<Row>, Option<String>) = match o.color_by {
        ColorMode::Top => {
            let kids = scene.children(scene.folder);
            let rows = kids
                .iter()
                .take(o.top)
                .enumerate()
                .map(|(i, &(id, size))| Row {
                    name: scene.display_name(id),
                    size,
                    color: item_color(i),
                    count: count_text(tree, id),
                })
                .collect();
            let rest = &kids[kids.len().min(o.top)..];
            let more = (!rest.is_empty()).then(|| {
                let size = rest.iter().map(|k| k.1).fold(0, u64::saturating_add);
                let noun = if rest.len() == 1 { "item" } else { "items" };
                format!(
                    "  … {} more {noun} ({})",
                    format_count(rest.len() as u64),
                    scene.format_size(size)
                )
            });
            (rows, more)
        }
        ColorMode::Ext => {
            let rows = scene
                .exts
                .iter()
                .take(o.top)
                .map(|e| Row {
                    name: e.label.clone(),
                    size: e.size,
                    color: scene.ext_label_color(&e.label),
                    count: files_text(e.files),
                })
                .collect();
            let rest = &scene.exts[scene.exts.len().min(o.top)..];
            let more = (!rest.is_empty()).then(|| {
                let size = rest.iter().map(|e| e.size).fold(0, u64::saturating_add);
                let noun = if rest.len() == 1 {
                    "extension"
                } else {
                    "extensions"
                };
                format!(
                    "  … {} more {noun} ({})",
                    format_count(rest.len() as u64),
                    scene.format_size(size)
                )
            });
            (rows, more)
        }
    };
    let list = list::render(&rows, scene.total(), o.width, o.si, color);
    let notes = notes(tree, o.width);

    let height = header.len()
        + map.as_ref().map_or(0, Frame::height)
        + list.height()
        + usize::from(more.is_some())
        + notes.len();
    let mut frame = Frame::new(o.width, height);
    for (y, line) in header.iter().enumerate() {
        frame.put_str(0, y, line, o.width, Style::PLAIN.bold());
    }
    let mut y = header.len();
    if let Some(map) = &map {
        frame.blit(map, 0, y);
        y += map.height();
    }
    frame.blit(&list, 0, y);
    y += list.height();
    let gray = if color { Style::fg(GRAY) } else { Style::PLAIN };
    if let Some(more) = more {
        frame.put_str(0, y, &more, o.width, gray);
        y += 1;
    }
    for (i, note) in notes.iter().enumerate() {
        frame.put_str(0, y + i, note, o.width, gray);
    }
    frame
}

/// The notes after the list: for each kind of entry the scan could not count and the user can do
/// something about, one short line that says where `--help` explains it (D-060).
fn notes(tree: &Tree, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    if tree.privacy_blocked() > 0 {
        let text = format!(
            "  Privacy blocked: see \"{}\" in tmdu --help to include them.",
            crate::cli::PRIVACY_HELP_TITLE
        );
        lines.extend(wrap(&text, width));
    }
    lines
}

/// `<path>  ·  <size>  ·  <files> files  ·  <dirs> dirs  ·  <seconds>s`, plus unreadable,
/// privacy-blocked, and skipped-mount counts when not zero. A path too long for the width is
/// shortened from the left. When the counts don't fit beside the totals they get a second line,
/// so they are never cut off (D-060).
fn header(scene: &Scene, summary: &Summary, total_width: usize) -> Vec<String> {
    let tree = scene.tree;
    let root = tree.node(Tree::ROOT);
    let totals = format!(
        "  ·  {}  ·  {}  ·  {} {}  ·  {:.1}s",
        scene.format_size(scene.total()),
        files_text(u64::from(root.files())),
        format_count(u64::from(root.dirs())),
        if root.dirs() == 1 { "dir" } else { "dirs" },
        summary.elapsed.as_secs_f64()
    );
    // Privacy-blocked folders are counted on their own, so the reason is plain (D-060).
    let privacy = tree.privacy_blocked();
    let unreadable = tree.errors().saturating_sub(privacy);
    let mut counts = Vec::new();
    if unreadable > 0 {
        counts.push(format!("{} unreadable", format_count(unreadable)));
    }
    if privacy > 0 {
        counts.push(format!("{} {PRIVACY_BLOCKED}", format_count(privacy)));
    }
    if tree.mounts_skipped() > 0 {
        let n = tree.mounts_skipped();
        let noun = if n == 1 { "mount" } else { "mounts" };
        counts.push(format!("{} {noun} skipped", format_count(n)));
    }
    let path = display_path(&summary.root);
    let line = |rest: &str| {
        let path_width = total_width.saturating_sub(width(rest));
        if path_width >= 8 {
            format!("{}{rest}", truncate_left(&path, path_width))
        } else {
            truncate(&format!("{path}{rest}"), total_width)
        }
    };
    let together = std::iter::once(totals.as_str())
        .chain(counts.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("  ·  ");
    if counts.is_empty() || total_width.saturating_sub(width(&together)) >= 8 {
        return vec![line(&together)];
    }
    vec![line(&totals), truncate(&counts.join("  ·  "), total_width)]
}
