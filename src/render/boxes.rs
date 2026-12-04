//! The box style (spec 10 §5, D-017): the treemap drawn with box-drawing lines on the character
//! grid, titles on each box's first inner row, small items gathered into "+N more".

use super::frame::{Frame, Style};
use super::palette::{Rgb, item_color};
use super::scene::{ColorMode, Hit, MapRender, NONE, REST, Scene};
use super::squarify::{Rect, squarify};
use super::text::{truncate, width};
use crate::scan::backend::Kind;
use crate::scan::tree::NodeId;

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

const LINE: Rgb = Rgb(95, 95, 95);
const EXT_LABEL: Rgb = Rgb(215, 215, 215);
const MORE_LABEL: Rgb = Rgb(140, 140, 140);
/// Children under this many layout units (about 4 columns × 2 rows) are lumped (spec 10 §5).
const MIN_AREA: f64 = 16.0;

/// The glyph for a grid point whose line segments are `bits` (spec 10 §5).
pub fn junction(bits: u8) -> Option<char> {
    let (u, d, l, r) = (
        bits & UP != 0,
        bits & DOWN != 0,
        bits & LEFT != 0,
        bits & RIGHT != 0,
    );
    Some(match (u, d, l, r) {
        (false, false, false, false) => return None,
        (false, false, _, _) => '─',
        (_, _, false, false) => '│',
        (true, true, false, true) => '├',
        (true, true, true, false) => '┤',
        (false, true, true, true) => '┬',
        (true, false, true, true) => '┴',
        (false, true, false, true) => '┌',
        (false, true, true, false) => '┐',
        (true, false, false, true) => '└',
        (true, false, true, false) => '┘',
        (true, true, true, true) => '┼',
    })
}

/// What a box shows.
enum BoxKind {
    Node(NodeId),
    More { count: usize },
}

struct Label {
    kind: BoxKind,
    size: u64,
    grid: (usize, usize, usize, usize),
    depth: u32,
    top: u16,
    subdivided: bool,
}

struct Layout<'a, 'b> {
    scene: &'b Scene<'a>,
    width: usize,
    height: usize,
    lines: Vec<u8>,
    hits: Vec<Hit>,
    labels: Vec<Label>,
    box_depth: u32,
    outlines: Vec<(u16, (usize, usize, usize, usize))>,
}

/// Draws the current folder as a `width × height` box map, nesting `box_depth` levels (1–6).
/// With `color` false everything is in the terminal's default color.
pub fn render(scene: &Scene, width: usize, height: usize, box_depth: u8, color: bool) -> MapRender {
    let mut layout = Layout {
        scene,
        width,
        height,
        lines: vec![0; width * height],
        hits: vec![Hit::NOTHING; width * height],
        labels: Vec::new(),
        box_depth: u32::from(box_depth.clamp(1, 6)),
        outlines: Vec::new(),
    };
    if width >= 2 && height >= 2 {
        // Lines run through cell centers; vertical units are half cells.
        #[allow(clippy::cast_precision_loss)]
        let space = Rect::new(0.0, 0.0, (width - 1) as f64, (2 * (height - 1)) as f64);
        layout.children(scene.folder, space, 1, NONE);
    }

    let mut frame = Frame::new(width, height);
    let line_style = if color { Style::fg(LINE) } else { Style::PLAIN };
    for y in 0..height {
        for x in 0..width {
            if let Some(c) = junction(layout.lines[y * width + x]) {
                frame.set(x, y, c, line_style);
            }
        }
    }
    let mut label_top = vec![NONE; width * height];
    for label in &layout.labels {
        layout.draw_label(&mut frame, &mut label_top, label, color);
    }
    MapRender {
        frame,
        hits: layout.hits,
        hits_width: width,
        pixels: Vec::new(),
        label_top,
        outlines: layout.outlines,
    }
}

/// The map with top-level box `selected` shown (spec 10 §5): its outline in the item's color and
/// bold, its inside on `item_color × 2/9`, its labels bold. Without color only the bold remains.
pub fn select(map: &MapRender, selected: u16, color: bool) -> Frame {
    let mut frame = map.frame.clone();
    let Some(&(_, (x0, y0, x1, y1))) = map.outlines.iter().find(|o| o.0 == selected) else {
        return frame;
    };
    let w = frame.width();
    let c = item_color(usize::from(selected));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let edge = x == x0 || x == x1 || y == y0 || y == y1;
            let cell = frame.cell_mut(x, y);
            if edge {
                if color {
                    cell.style.fg = Some(c);
                }
                cell.style.bold = true;
            } else {
                if color {
                    cell.style.bg = Some(c.scale(2, 9));
                }
                if map.label_top[y * w + x] == selected {
                    cell.style.bold = true;
                }
            }
        }
    }
    frame
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped at 0; screens are small.
fn line(v: f64) -> usize {
    v.round().max(0.0) as usize
}

impl Layout<'_, '_> {
    /// Lays out the children of `dir` in `rect` as boxes of level `depth`.
    fn children(&mut self, dir: NodeId, rect: Rect, depth: u32, top: u16) {
        let kids = self.scene.children(dir);
        let kids: Vec<(NodeId, u64)> = kids.into_iter().filter(|k| k.1 > 0).collect();
        let total: u64 = kids.iter().map(|k| k.1).fold(0, u64::saturating_add);
        if total == 0 {
            return;
        }
        #[allow(clippy::cast_precision_loss)]
        let scale = rect.w() * rect.h() / total as f64;
        #[allow(clippy::cast_precision_loss)]
        let kept = kids
            .iter()
            .take_while(|k| k.1 as f64 * scale >= MIN_AREA)
            .count();
        let rest_size: u64 = kids[kept..]
            .iter()
            .map(|k| k.1)
            .fold(0, u64::saturating_add);
        #[allow(clippy::cast_precision_loss)]
        let mut sizes: Vec<f64> = kids[..kept].iter().map(|k| k.1 as f64).collect();
        if kept < kids.len() {
            #[allow(clippy::cast_precision_loss)]
            sizes.push(rest_size as f64);
        }
        let rects = squarify(&sizes, rect);
        for (k, &(child, size)) in kids[..kept].iter().enumerate() {
            let child_top = if depth == 1 {
                u16::try_from(k).unwrap_or(REST - 1).min(REST - 1)
            } else {
                top
            };
            self.add_box(BoxKind::Node(child), size, rects[k], depth, child_top);
        }
        if kept < kids.len() {
            let more_top = if depth == 1 { REST } else { top };
            let count = kids.len() - kept;
            self.add_box(
                BoxKind::More { count },
                rest_size,
                rects[kept],
                depth,
                more_top,
            );
        }
    }

    fn add_box(&mut self, kind: BoxKind, size: u64, rect: Rect, depth: u32, top: u16) {
        let x0 = line(rect.x0).min(self.width - 1);
        let x1 = line(rect.x1).min(self.width - 1);
        let y0 = line(rect.y0 / 2.0).min(self.height - 1);
        let y1 = line(rect.y1 / 2.0).min(self.height - 1);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        self.outline(x0, y0, x1, y1);
        if depth == 1 {
            self.outlines.push((top, (x0, y0, x1, y1)));
        }
        let node = match kind {
            BoxKind::Node(id) => id,
            BoxKind::More { .. } => NodeId::MAX,
        };
        for y in y0 + 1..y1 {
            for x in x0 + 1..x1 {
                self.hits[y * self.width + x] = Hit { top, node };
            }
        }
        let tree = self.scene.tree;
        let subdivided = match kind {
            BoxKind::Node(id) => {
                depth < self.box_depth
                    && tree.node(id).kind() == Kind::Dir
                    && self.scene.children(id).iter().any(|k| k.1 > 0)
                    && x1 - x0 + 1 >= 8
                    && y1 - y0 + 1 >= 5
            }
            BoxKind::More { .. } => false,
        };
        self.labels.push(Label {
            kind,
            size,
            grid: (x0, y0, x1, y1),
            depth,
            top,
            subdivided,
        });
        if let (true, BoxKind::Node(id)) = (subdivided, &self.labels[self.labels.len() - 1].kind) {
            // Children start one row below the top edge; the title covers their top line.
            let id = *id;
            #[allow(clippy::cast_precision_loss)]
            let inner = Rect::new(rect.x0, ((y0 + 1) * 2) as f64, rect.x1, rect.y1);
            self.children(id, inner, depth + 1, top);
        }
    }

    fn outline(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        let w = self.width;
        for x in x0..=x1 {
            for y in [y0, y1] {
                let mut bits = 0;
                if x > x0 {
                    bits |= LEFT;
                }
                if x < x1 {
                    bits |= RIGHT;
                }
                self.lines[y * w + x] |= bits;
            }
        }
        for y in y0..=y1 {
            for x in [x0, x1] {
                let mut bits = 0;
                if y > y0 {
                    bits |= UP;
                }
                if y < y1 {
                    bits |= DOWN;
                }
                self.lines[y * w + x] |= bits;
            }
        }
    }

    fn draw_label(&self, frame: &mut Frame, label_top: &mut [u16], label: &Label, color: bool) {
        let (x0, y0, x1, y1) = label.grid;
        if x1 - x0 < 3 || y1 - y0 < 2 {
            return; // fewer than 2 inner columns or 1 inner row
        }
        let (cols, rows) = (x1 - x0 - 1, y1 - y0 - 1);
        let scene = self.scene;
        let size = scene.format_size(label.size);
        let (name, size_line) = match label.kind {
            BoxKind::Node(id) => (
                scene.display_name(id),
                format!("{size} {}%", scene.percent(label.size)),
            ),
            BoxKind::More { count } => (format!("+{count} more"), size.clone()),
        };

        let mut lines = Vec::new();
        if label.subdivided || rows == 1 {
            let one = format!("{name} {size_line}");
            if width(&one) <= cols {
                lines.push(one);
            } else {
                lines.push(truncate(&name, cols));
            }
        } else {
            lines.push(truncate(&name, cols));
            if width(&size_line) <= cols {
                lines.push(size_line);
            } else if width(&size) <= cols {
                lines.push(size);
            }
        }

        let fg = match (&label.kind, scene.color) {
            (BoxKind::More { .. }, _) => MORE_LABEL,
            (_, ColorMode::Top) if label.top < REST => item_color(usize::from(label.top)),
            (_, ColorMode::Top) => super::palette::OTHER,
            (_, ColorMode::Ext) => EXT_LABEL,
        };
        let mut style = if color { Style::fg(fg) } else { Style::PLAIN };
        if label.depth == 1 {
            style = style.bold();
        }
        for (i, text) in lines.iter().enumerate() {
            let y = y0 + 1 + i;
            let used = frame.put_str(x0 + 1, y, text, cols, style);
            let start = y * frame.width() + x0 + 1;
            label_top[start..start + used].fill(label.top);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junction_table() {
        let cases = [
            (0, None),
            (LEFT, Some('─')),
            (RIGHT, Some('─')),
            (LEFT | RIGHT, Some('─')),
            (UP, Some('│')),
            (DOWN, Some('│')),
            (UP | DOWN, Some('│')),
            (UP | DOWN | RIGHT, Some('├')),
            (UP | DOWN | LEFT, Some('┤')),
            (DOWN | LEFT | RIGHT, Some('┬')),
            (UP | LEFT | RIGHT, Some('┴')),
            (DOWN | RIGHT, Some('┌')),
            (DOWN | LEFT, Some('┐')),
            (UP | RIGHT, Some('└')),
            (UP | LEFT, Some('┘')),
            (UP | DOWN | LEFT | RIGHT, Some('┼')),
        ];
        for (bits, glyph) in cases {
            assert_eq!(junction(bits), glyph, "bits {bits:04b}");
        }
    }
}
