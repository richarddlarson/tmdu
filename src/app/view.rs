//! Draws the explorer (spec 11 §4, Layout): `compose` turns the state into a frame, reusing the
//! map's layout while only the selection or hover changes.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use super::state::{MapStyle, Overlay, State, Target, View};
use crate::cli::{KEYS_HELP, PRIVACY_HELP, PRIVACY_HELP_TITLE};
use crate::render::frame::{Depth, Frame, Style};
use crate::render::list::{List, Row};
use crate::render::palette::{OTHER, Rgb, item_color};
use crate::render::scene::{
    ColorMode, MapRender, NONE, PRIVACY_BLOCKED, REST, Scene, count_text, files_text, flag_labels,
    node_path, relative_path,
};
use crate::render::text::{
    format_count, format_size, sanitize_str, truncate, truncate_left, width, wrap,
};
use crate::render::{boxes, shaded};
use crate::scan::backend::{Flags, Kind};
use crate::scan::tree::{NodeId, SizeMode, Tree};
use crate::term::clipboard::Route;

/// Header and status line background (spec 11 §4).
const BAR: Rgb = Rgb(35, 38, 52);
const GRAY: Rgb = Rgb(140, 140, 140);
const HELP_BORDER: Rgb = Rgb(95, 95, 95);
/// The smallest terminal the explorer draws in.
const MIN_WIDTH: usize = 30;
const MIN_HEIGHT: usize = 8;
/// While a folder is still being scanned its layout is rebuilt at most this often, or less often
/// when building it is slow (D-051).
const REBUILD_EVERY: Duration = Duration::from_millis(50);

/// What identifies a map layout (spec 11 §4, Behavior details).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Key {
    folder: NodeId,
    width: usize,
    height: usize,
    style: MapStyle,
    color_by: ColorMode,
    box_depth: u8,
    shaded_depth: Option<u32>,
    size_mode: SizeMode,
    color: bool,
}

struct Entry {
    key: Key,
    version: u64,
    /// The folder was still being scanned when this was built.
    growing: bool,
    built: Instant,
    cost: Duration,
    map: MapRender,
    /// The top-level items in the order the map numbers them.
    tops: Vec<NodeId>,
    /// Extension mode: the legend, `(label, size, color)`.
    legend: Vec<(String, u64, Rgb)>,
}

/// The last map layout, kept between frames.
#[derive(Default)]
pub struct MapCache {
    entry: Option<Entry>,
}

/// Where things are on the screen, for the pointer and for scrolling.
#[derive(Debug, Clone, Copy, Default)]
pub struct Geometry {
    /// The map's first row and its height (it spans the full width).
    pub map: Option<(usize, usize)>,
    /// The list's first row and its height.
    pub list: Option<(usize, usize)>,
    /// The first item shown in the list.
    pub list_first: usize,
}

/// A composed screen.
pub struct Screen {
    pub frame: Frame,
    pub geometry: Geometry,
    /// The map was not rebuilt to follow the scan this time; draw again soon.
    pub stale: bool,
}

/// Draws the whole explorer screen, `width × height`, at time `now` (which only paces rebuilding
/// layouts while scanning).
pub fn compose(
    state: &State,
    cache: &mut MapCache,
    width: usize,
    height: usize,
    now: Instant,
) -> Screen {
    let mut frame = Frame::new(width, height);
    let mut geometry = Geometry::default();
    let mut behind = false;
    if width < MIN_WIDTH || height < MIN_HEIGHT {
        let text = truncate("terminal too small", width);
        let x = width.saturating_sub(width_of(&text)) / 2;
        if height > 0 {
            frame.put_str(x, height / 2, &text, width, Style::PLAIN);
        }
        return Screen {
            frame,
            geometry,
            stale: behind,
        };
    }
    let color = state.depth != Depth::None;
    let items = state.items();
    let selected = state.selected_index(&items);

    header(&mut frame, state, width, color);

    // Body rows: everything but the header, status line, and key hints.
    let body = height - 3;
    let legend =
        usize::from(state.style == MapStyle::Shaded && state.color_by == ColorMode::Ext && color);
    let (map_rows, list_rows) = match state.view {
        View::MapAndList => {
            let list = items.len().min((body / 3).max(4));
            (body - list - legend.min(body - list), list)
        }
        View::Map => (body - legend, 0),
        View::List => (0, body),
    };
    let legend = if state.view == View::List { 0 } else { legend };
    let mut y = 1;

    if map_rows > 0 {
        geometry.map = Some((y, map_rows));
        behind = draw_map(&mut frame, state, cache, &items, y, map_rows, now);
        y += map_rows;
    }
    if legend > 0 {
        if let Some(entry) = &cache.entry {
            draw_legend(&mut frame, &entry.legend, y, width, state.si);
        }
        y += 1;
    }
    if list_rows > 0 && !items.is_empty() {
        let shown = list_rows.min(items.len());
        let first = list_first(state.list_top, selected, shown, items.len());
        let rows: Vec<Row> = items
            .iter()
            .enumerate()
            .map(|(i, &(id, size))| Row {
                name: display_name(&state.tree, id),
                size,
                color: match state.color_by {
                    ColorMode::Top => item_color(i),
                    ColorMode::Ext => OTHER,
                },
                count: count_text(&state.tree, id),
            })
            .collect();
        let list = List {
            rows: &rows,
            total: state.tree.node(state.folder).size(state.tree.size_mode()),
            si: state.si,
            color,
        };
        frame.blit(&list.window(first..first + shown, selected, width), 0, y);
        geometry.list = Some((y, shown));
        geometry.list_first = first;
    } else if list_rows > 0 && map_rows == 0 {
        frame.put_str(1, y, "(empty)", width - 1, Style::PLAIN);
    }

    status(&mut frame, state, height - 2, width, color);
    hints(&mut frame, state, height - 1, width, color);
    match state.overlay {
        Some(Overlay::Help) => overlay(&mut frame, "Help", KEYS_HELP, color),
        Some(Overlay::PrivacyBlocked) => {
            overlay(&mut frame, PRIVACY_HELP_TITLE, PRIVACY_HELP, color);
        }
        None => {}
    }
    Screen {
        frame,
        geometry,
        stale: behind,
    }
}

/// The first list row to show so the selection is visible, moving as little as possible.
fn list_first(previous: usize, selected: Option<usize>, shown: usize, len: usize) -> usize {
    let mut first = previous.min(len.saturating_sub(shown));
    if let Some(sel) = selected {
        if sel < first {
            first = sel;
        } else if sel >= first + shown {
            first = sel + 1 - shown;
        }
    }
    first
}

fn display_name(tree: &Tree, id: NodeId) -> String {
    let mut name = crate::render::text::sanitize_name(tree.name(id));
    if tree.node(id).kind() == Kind::Dir {
        name.push('/');
    }
    name
}

/// Draws the map (or `(empty)`) into rows `y..y + rows`. Returns true if the layout is behind the
/// scan.
fn draw_map(
    frame: &mut Frame,
    state: &State,
    cache: &mut MapCache,
    items: &[(NodeId, u64)],
    y: usize,
    rows: usize,
    now: Instant,
) -> bool {
    let width = frame.width();
    let tree = &state.tree;
    let total = tree.node(state.folder).size(tree.size_mode());
    if total == 0 || !items.iter().any(|k| k.1 > 0) {
        frame.put_str(1, y, "(empty)", width - 1, Style::PLAIN);
        return false;
    }
    let behind = cache.update(state, width, rows, now);
    let Some(entry) = &cache.entry else {
        return behind;
    };
    // An item too small for its own tile is in the rest tile, which then stays lit.
    let top = state.selected.map_or(NONE, |sel| {
        entry
            .tops
            .iter()
            .position(|&t| t == sel)
            .and_then(|i| u16::try_from(i).ok())
            .unwrap_or(REST)
    });
    let color = state.depth != Depth::None;
    let map = match (entry.key.style, top) {
        (_, NONE) => entry.map.frame.clone(),
        (MapStyle::Shaded, _) => shaded::select(&entry.map, top),
        (MapStyle::Boxes, _) => boxes::select(&entry.map, top, color),
    };
    frame.blit(&map, 0, y);
    behind
}

impl MapCache {
    /// Makes sure the cached layout fits the state. Returns true when it is out of date with the
    /// scan but was kept to pace rebuilds.
    fn update(&mut self, state: &State, width: usize, height: usize, now: Instant) -> bool {
        let color = state.depth != Depth::None;
        let key = Key {
            folder: state.folder,
            width,
            height,
            style: state.style,
            color_by: state.color_by,
            box_depth: state.box_depth,
            shaded_depth: state.shaded_depth,
            size_mode: state.tree.size_mode(),
            color,
        };
        if let Some(entry) = &self.entry
            && entry.key == key
        {
            if entry.version == state.version || !entry.growing {
                return false;
            }
            if now < entry.built + REBUILD_EVERY.max(entry.cost * 4) {
                return true;
            }
        }
        let started = Instant::now();
        let tree = &state.tree;
        let scene = Scene::new(tree, state.folder, state.color_by, state.si);
        let map = match state.style {
            MapStyle::Shaded => shaded::render(&scene, width, height, state.shaded_depth),
            MapStyle::Boxes => boxes::render(&scene, width, height, state.box_depth, color),
        };
        let tops = scene.children(state.folder).iter().map(|k| k.0).collect();
        let legend = scene
            .exts
            .iter()
            .take(12)
            .map(|e| (e.label.clone(), e.size, scene.ext_label_color(&e.label)))
            .collect();
        self.entry = Some(Entry {
            key,
            version: state.version,
            growing: tree.node(state.folder).flags().contains(Flags::SCANNING),
            built: now,
            cost: started.elapsed(),
            map,
            tops,
            legend,
        });
        false
    }
}

/// What is under the pointer at `(col, row)`, as last composed.
pub fn target(
    state: &State,
    cache: &MapCache,
    geometry: &Geometry,
    col: usize,
    row: usize,
) -> Target {
    if let Some((y, rows)) = geometry.map
        && (y..y + rows).contains(&row)
        && let Some(entry) = &cache.entry
    {
        let map = &entry.map;
        // The shaded style has two pixels per cell; take the upper one.
        let pixel_row = if map.pixels.is_empty() {
            row - y
        } else {
            2 * (row - y)
        };
        let Some(hit) = map.hits.get(pixel_row * map.hits_width + col) else {
            return Target::Nothing;
        };
        if hit.top >= REST || hit.node == NodeId::MAX {
            return Target::Nothing;
        }
        return match entry.tops.get(usize::from(hit.top)) {
            Some(&top) if state.tree.node(top).parent() == Some(state.folder) => Target::Map {
                top,
                deepest: hit.node,
            },
            _ => Target::Nothing,
        };
    }
    if let Some((y, rows)) = geometry.list
        && (y..y + rows).contains(&row)
    {
        let items = state.items();
        if let Some(&(id, _)) = items.get(geometry.list_first + row - y) {
            return Target::Row(id);
        }
    }
    Target::Nothing
}

/// Row 1: the current path, and the scan's progress or the folder's totals (spec 11 §4).
fn header(frame: &mut Frame, state: &State, width: usize, color: bool) {
    let tree = &state.tree;
    let mode = tree.size_mode();
    let style = if color {
        Style::PLAIN.on(BAR).bold()
    } else {
        Style::PLAIN.bold()
    };
    frame.fill(0, 0, width, ' ', style);
    let right = if state.scanning {
        let root = tree.node(Tree::ROOT);
        let entries = u64::from(root.files()) + u64::from(root.dirs());
        let secs = state.elapsed.as_secs_f64();
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let rate = if secs > 0.0 {
            (entries as f64 / secs) as u64
        } else {
            0
        };
        format!(
            "scanning… {} · {} · {secs:.1}s · {}/s",
            format_count(entries),
            format_size(root.size(mode), state.si),
            format_count(rate)
        )
    } else {
        let folder = tree.node(state.folder);
        format!(
            "{} · {}",
            format_size(folder.size(mode), state.si),
            files_text(u64::from(folder.files()))
        )
    };
    let path = node_path(tree, &state.root, state.folder);
    let room = width.saturating_sub(width_of(&right) + 4);
    if room >= 8 {
        frame.put_str(1, 0, &truncate_left(&path, room), room, style);
        let x = width - 1 - width_of(&right);
        frame.put_str(x, 0, &right, width_of(&right), style);
    } else {
        frame.put_str(1, 0, &truncate_left(&path, width - 2), width - 2, style);
    }
}

fn width_of(text: &str) -> usize {
    width(text)
}

/// The extension legend: `■ .ext size` for as many as fit (spec 10 §7).
fn draw_legend(frame: &mut Frame, legend: &[(String, u64, Rgb)], y: usize, width: usize, si: bool) {
    let mut x = 1;
    for (label, size, color) in legend {
        let text = format!("{label} {}", format_size(*size, si));
        let need = 2 + width_of(&text);
        if x + need >= width {
            break;
        }
        frame.set(x, y, '■', Style::fg(*color));
        frame.put_str(x + 2, y, &text, need - 2, Style::PLAIN);
        x += need + 2;
    }
}

/// The status line: a message, or the hovered item, or the selected one (spec 11 §4).
fn status(frame: &mut Frame, state: &State, y: usize, width: usize, color: bool) {
    let style = if color {
        Style::PLAIN.on(BAR)
    } else {
        Style::PLAIN
    };
    frame.fill(0, y, width, ' ', style);
    let text = if let Some(message) = &state.message {
        message.to_string()
    } else if let Some(copied) = &state.copied {
        // The path's end, where its name is, stays when it is shortened.
        let label = match copied.route {
            Route::System => "copied: ",
            Route::Terminal => "copied through the terminal: ",
            Route::Unconfirmed => "sent to the terminal (may be ignored): ",
        };
        let room = (width - 2).saturating_sub(label.len());
        format!(
            "{label}{}",
            truncate_left(&sanitize_str(&copied.path), room)
        )
    } else if let Some(revealed) = &state.revealed {
        let label = revealed.how.label();
        let room = (width - 2).saturating_sub(label.len());
        format!(
            "{label}{}",
            truncate_left(&sanitize_str(&revealed.path), room)
        )
    } else if let Some(node) = state.described() {
        describe(state, node)
    } else {
        String::new()
    };
    frame.put_str(1, y, &truncate(&text, width - 2), width - 2, style);
}

/// `<relative path>  <size>  <percent>%  <files> files  <dirs> dirs`, plus flags.
fn describe(state: &State, id: NodeId) -> String {
    let tree = &state.tree;
    let mode = tree.size_mode();
    let node = tree.node(id);
    let size = node.size(mode);
    let total = tree.node(state.folder).size(mode);
    #[allow(clippy::cast_precision_loss)]
    let pct = if total == 0 {
        0.0
    } else {
        size as f64 / total as f64 * 100.0
    };
    let mut text = format!(
        "{}  {}  {pct:.1}%",
        relative_path(tree, state.folder, id),
        format_size(size, state.si)
    );
    // A folder that could not be read has no counts to show.
    if node.kind() == Kind::Dir && !node.flags().contains(Flags::UNREADABLE) {
        let dirs = node.dirs();
        let _ = write!(
            text,
            "  {}  {} {}",
            files_text(u64::from(node.files())),
            format_count(u64::from(dirs)),
            if dirs == 1 { "dir" } else { "dirs" }
        );
    }
    for name in flag_labels(node.flags()) {
        text.push_str("  · ");
        text.push_str(name);
        if name == PRIVACY_BLOCKED {
            // Opening it explains why (D-060).
            text.push_str(", ⏎ explains");
        }
    }
    if node.flags().contains(Flags::SCANNING) {
        text.push_str("  · scanning…");
    }
    text
}

/// The key hints line, cut to the width (spec 11 §4).
fn hints(frame: &mut Frame, state: &State, y: usize, width: usize, color: bool) {
    let style = match state.style {
        MapStyle::Shaded => "shaded",
        MapStyle::Boxes => "boxes",
    };
    let middle = match state.style {
        MapStyle::Shaded => format!(
            "c color:{}",
            match state.color_by {
                ColorMode::Top => "top",
                ColorMode::Ext => "ext",
            }
        ),
        MapStyle::Boxes => format!("+/- depth:{}", state.box_depth),
    };
    let view = match state.view {
        View::MapAndList => "map+list",
        View::Map => "map",
        View::List => "list",
    };
    let text = format!(
        "↑↓ select  ⏎/→ open  ⌫/← back  s style:{style}  {middle}  v view:{view}  y copy  ? help  q quit"
    );
    let paint = if color { Style::fg(GRAY) } else { Style::PLAIN };
    frame.put_str(1, y, &truncate(&text, width - 1), width - 1, paint);
}

/// An overlay (D-060): a titled box over the middle of the screen, the same for the key help
/// and for every explanation, with `text`'s lines wrapped to fit and a closing hint. Any key
/// closes it.
fn overlay(frame: &mut Frame, title: &str, text: &str, color: bool) {
    let (w, h) = (frame.width(), frame.height());
    // Two columns of border and two of padding around the text.
    let max = w.saturating_sub(4);
    // Text indented for `--help` loses its common indentation here.
    let indent = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start_matches(' ').len())
        .min()
        .unwrap_or(0);
    let mut lines: Vec<String> = text
        .lines()
        .flat_map(|line| wrap(line.get(indent..).unwrap_or(""), max))
        .collect();
    lines.push(String::new());
    lines.push("Press any key to close.".to_owned());
    let inner_w = lines.iter().map(|l| width_of(l)).max().unwrap_or(0) + 2;
    let box_w = (inner_w + 2).min(w);
    let box_h = (lines.len() + 2).min(h);
    let (x0, y0) = ((w - box_w) / 2, (h - box_h) / 2);
    let inside = if color {
        Style::PLAIN.on(BAR)
    } else {
        Style::PLAIN
    };
    let border = if color {
        Style::fg(HELP_BORDER).on(BAR)
    } else {
        Style::PLAIN
    };
    for y in y0..y0 + box_h {
        frame.fill(x0, y, box_w, ' ', inside);
    }
    let (x1, y1) = (x0 + box_w - 1, y0 + box_h - 1);
    frame.fill(x0 + 1, y0, box_w - 2, '─', border);
    frame.fill(x0 + 1, y1, box_w - 2, '─', border);
    for y in y0 + 1..y1 {
        frame.set(x0, y, '│', border);
        frame.set(x1, y, '│', border);
    }
    frame.set(x0, y0, '┌', border);
    frame.set(x1, y0, '┐', border);
    frame.set(x0, y1, '└', border);
    frame.set(x1, y1, '┘', border);
    let title = format!(" {title} ");
    frame.put_str(x0 + 2, y0, &title, box_w.saturating_sub(4), inside.bold());
    for (i, line) in lines.iter().enumerate().take(box_h.saturating_sub(2)) {
        let max = box_w.saturating_sub(4);
        frame.put_str(x0 + 2, y0 + 1 + i, &truncate(line, max), max, inside);
    }
}
