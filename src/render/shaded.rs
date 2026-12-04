//! The shaded style (spec 10 §2–4, D-016): a cushion treemap painted into a pixel canvas twice as
//! tall as the map, encoded as half-block cells, with labels.

use super::frame::{Cell, Frame, Glyph, Style};
use super::palette::{EMPTY, OTHER, Rgb, item_color};
use super::scene::{ColorMode, Hit, MapRender, NONE, REST, Scene};
use super::squarify::{Rect, squarify};
use super::text::{truncate, width};
use crate::scan::backend::Kind;
use crate::scan::tree::NodeId;

/// The layout never descends more than this many levels (spec 17 §2).
pub const MAX_DEPTH: u32 = 256;

/// Surface coefficients of a cushion: `[x², x, y², y]`.
type Surface = [f64; 4];

/// A rectangle that gets a label, in pixels.
struct LabelRect {
    px: (usize, usize, usize, usize),
    node: NodeId,
    size: u64,
    top: u16,
}

struct Painter<'a, 'b> {
    scene: &'b Scene<'a>,
    width: usize,
    height: usize,
    color: Vec<Rgb>,
    hits: Vec<Hit>,
    depth_limit: u32,
    level1: Vec<LabelRect>,
    level2: Vec<LabelRect>,
    /// Depth-1 rectangles (including the rest tile), for the darker seams.
    seams1: Vec<(usize, usize, usize, usize)>,
}

/// Draws the current folder as a `width × height` cell map. `depth_limit` is `-d` (`None`: all
/// levels, up to `MAX_DEPTH`).
pub fn render(scene: &Scene, width: usize, height: usize, depth_limit: Option<u32>) -> MapRender {
    let (pw, ph) = (width, height * 2);
    let mut p = Painter {
        scene,
        width: pw,
        height: ph,
        color: vec![EMPTY; pw * ph],
        hits: vec![Hit::NOTHING; pw * ph],
        depth_limit: depth_limit.unwrap_or(MAX_DEPTH).clamp(1, MAX_DEPTH),
        level1: Vec::new(),
        level2: Vec::new(),
        seams1: Vec::new(),
    };
    #[allow(clippy::cast_precision_loss)] // Screen sizes.
    let full = Rect::new(0.0, 0.0, pw as f64, ph as f64);
    p.node(scene.folder, full, 0, [0.0; 4], NONE);
    for (x0, y0, x1, y1) in std::mem::take(&mut p.seams1) {
        if x1 - x0 >= 2 && y1 - y0 >= 2 {
            p.seam(x0, y0, x1, y1, 2, 5);
        }
    }
    let mut frame = p.encode();
    let label_top = p.labels(&mut frame);
    MapRender {
        frame,
        hits: p.hits,
        hits_width: pw,
        pixels: p.color,
        label_top,
        outlines: Vec::new(),
    }
}

/// Labels of items other than the selected one (spec 10 §4).
const DIM_LABEL: Rgb = Rgb(120, 120, 120);

/// A pixel of an item that is not selected: `c × 0.33 + 10` per channel.
fn dim(c: Rgb) -> Rgb {
    let f = |x: u8| u8::try_from(u16::from(x) * 33 / 100 + 10).unwrap_or(u8::MAX);
    Rgb(f(c.0), f(c.1), f(c.2))
}

/// The map with top-level item `selected` shown (spec 10 §4): every other pixel dimmed and every
/// other label gray. Only the cells are encoded again; the layout is reused.
pub fn select(map: &MapRender, selected: u16) -> Frame {
    let mut frame = map.frame.clone();
    let w = frame.width();
    let pixel = |i: usize| {
        let c = map.pixels[i];
        if map.hits[i].top == selected {
            c
        } else {
            dim(c)
        }
    };
    for row in 0..frame.height() {
        for col in 0..w {
            let upper = pixel(2 * row * w + col);
            let lower = pixel((2 * row + 1) * w + col);
            let label = map.label_top[row * w + col];
            let cell = frame.cell_mut(col, row);
            if label == NONE {
                *cell = encode_cell(upper, lower);
            } else {
                cell.style.bg = Some(upper.average(lower));
                if label != selected {
                    cell.style.fg = Some(DIM_LABEL);
                }
            }
        }
    }
    frame
}

/// One half-block cell (spec 10 §4): a space when both pixels are equal, otherwise `▀` with the
/// upper pixel in front.
fn encode_cell(upper: Rgb, lower: Rgb) -> Cell {
    if upper == lower {
        Cell {
            glyph: Glyph::Char(' '),
            style: Style::PLAIN.on(upper),
        }
    } else {
        Cell {
            glyph: Glyph::Char('▀'),
            style: Style::fg(upper).on(lower),
        }
    }
}

/// The cushion height of level `depth`: `0.7 × 0.85^depth`.
fn ridge_height(depth: u32) -> f64 {
    0.7 * 0.85f64.powi(i32::try_from(depth).unwrap_or(i32::MAX))
}

/// Adds a node's parabolic ridge to the surface (spec 10 §3).
fn add_ridge(mut s: Surface, r: Rect, h: f64) -> Surface {
    let (w, hh) = (r.w(), r.h());
    if w > 0.0 {
        s[1] += 4.0 * h * (2.0 * r.x0 + w) / w;
        s[0] -= 4.0 * h / w;
    }
    if hh > 0.0 {
        s[3] += 4.0 * h * (2.0 * r.y0 + hh) / hh;
        s[2] -= 4.0 * h / hh;
    }
    s
}

/// The brightness of a pixel center on a cushion surface, lit from the upper left.
fn shade(s: &Surface, x: f64, y: f64) -> f64 {
    // L = normalize(−1, −1, 10).
    const NORM: f64 = 10.099_504_938_362_077; // sqrt(1 + 1 + 100)
    const L: (f64, f64, f64) = (-1.0 / NORM, -1.0 / NORM, 10.0 / NORM);
    let nx = -(2.0 * s[0] * x + s[1]);
    let ny = -(2.0 * s[2] * y + s[3]);
    let cos = (nx * L.0 + ny * L.1 + L.2) / (nx * nx + ny * ny + 1.0).sqrt();
    if cos > 0.0 { 0.40 + 0.75 * cos } else { 0.40 }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped to 0..=255.
fn lit(c: Rgb, v: f64) -> Rgb {
    let f = |x: u8| (f64::from(x) * v).floor().clamp(0.0, 255.0) as u8;
    Rgb(f(c.0), f(c.1), f(c.2))
}

impl Painter<'_, '_> {
    fn node(&mut self, id: NodeId, rect: Rect, depth: u32, s: Surface, top: u16) {
        let px = rect.pixels();
        let (x0, y0, x1, y1) = clamp_px(px, self.width, self.height);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let s = add_ridge(s, rect, ridge_height(depth));
        let size = self.scene.size(id);
        match depth {
            1 => {
                self.level1.push(LabelRect {
                    px: (x0, y0, x1, y1),
                    node: id,
                    size,
                    top,
                });
                self.seams1.push((x0, y0, x1, y1));
            }
            2 => self.level2.push(LabelRect {
                px: (x0, y0, x1, y1),
                node: id,
                size,
                top,
            }),
            _ => {}
        }

        let tree = self.scene.tree;
        let kids = if tree.node(id).kind() == Kind::Dir {
            self.scene.children(id)
        } else {
            Vec::new()
        };
        let total: u64 = kids.iter().map(|k| k.1).fold(0, u64::saturating_add);
        if kids.is_empty() || total == 0 || depth >= self.depth_limit || (x1 - x0) * (y1 - y0) <= 1
        {
            let color = self.leaf_color(id, top);
            self.paint((x0, y0, x1, y1), &s, color, top, id);
            return;
        }

        // Keep children that get at least half a pixel; lump the rest into one tile, placed last.
        #[allow(clippy::cast_precision_loss)]
        let scale = rect.w() * rect.h() / total as f64;
        #[allow(clippy::cast_precision_loss)]
        let kept = kids
            .iter()
            .take_while(|k| k.1 as f64 * scale >= 0.5)
            .count();
        let rest_size: u64 = kids[kept..]
            .iter()
            .map(|k| k.1)
            .fold(0, u64::saturating_add);
        #[allow(clippy::cast_precision_loss)]
        let mut sizes: Vec<f64> = kids[..kept].iter().map(|k| k.1 as f64).collect();
        if rest_size > 0 {
            #[allow(clippy::cast_precision_loss)]
            sizes.push(rest_size as f64);
        }
        let rects = squarify(&sizes, rect);
        for (k, &(child, _)) in kids[..kept].iter().enumerate() {
            let child_top = if depth == 0 {
                u16::try_from(k).unwrap_or(REST - 1).min(REST - 1)
            } else {
                top
            };
            self.node(child, rects[k], depth + 1, s, child_top);
        }
        if rest_size > 0 {
            let r = rects[kept];
            let rp = clamp_px(r.pixels(), self.width, self.height);
            if rp.2 > rp.0 && rp.3 > rp.1 {
                let rs = add_ridge(s, r, ridge_height(depth + 1));
                let rest_top = if depth == 0 { REST } else { top };
                let color = match self.scene.color {
                    ColorMode::Top if depth > 0 => top_color(top),
                    _ => OTHER,
                };
                self.paint(rp, &rs, color, rest_top, id);
                if depth == 0 {
                    self.seams1.push(rp);
                }
            }
        }
    }

    fn leaf_color(&self, id: NodeId, top: u16) -> Rgb {
        match self.scene.color {
            ColorMode::Top => top_color(top),
            ColorMode::Ext => self.scene.ext_color(id),
        }
    }

    fn paint(
        &mut self,
        px: (usize, usize, usize, usize),
        s: &Surface,
        color: Rgb,
        top: u16,
        node: NodeId,
    ) {
        let (x0, y0, x1, y1) = px;
        let hit = Hit { top, node };
        for y in y0..y1 {
            #[allow(clippy::cast_precision_loss)]
            let fy = y as f64 + 0.5;
            for x in x0..x1 {
                #[allow(clippy::cast_precision_loss)]
                let fx = x as f64 + 0.5;
                let i = y * self.width + x;
                self.color[i] = lit(color, shade(s, fx, fy));
                self.hits[i] = hit;
            }
        }
        if x1 - x0 >= 3 && y1 - y0 >= 3 {
            self.seam(x0, y0, x1, y1, 2, 3);
        }
    }

    /// Darkens the rightmost column and bottom row of a rectangle by `num / den`.
    fn seam(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, num: u16, den: u16) {
        for y in y0..y1 {
            let i = y * self.width + x1 - 1;
            self.color[i] = self.color[i].scale(num, den);
        }
        for x in x0..x1 - 1 {
            let i = (y1 - 1) * self.width + x;
            self.color[i] = self.color[i].scale(num, den);
        }
    }

    /// Half-block encoding (spec 10 §4): each cell shows an upper and a lower pixel.
    fn encode(&self) -> Frame {
        let (w, h) = (self.width, self.height / 2);
        let mut frame = Frame::new(w, h);
        for row in 0..h {
            for col in 0..w {
                let upper = self.color[2 * row * w + col];
                let lower = self.color[(2 * row + 1) * w + col];
                *frame.cell_mut(col, row) = encode_cell(upper, lower);
            }
        }
        frame
    }

    /// Draws the labels: depth-1 rectangles first, then depth-2, each group largest first
    /// (spec 10 §4). A cell that already holds label text is never overwritten. Returns, per cell,
    /// the top-level index of the label drawn there, or `NONE`.
    fn labels(&mut self, frame: &mut Frame) -> Vec<u16> {
        let mut taken = vec![NONE; frame.width() * frame.height()];
        let mut level1 = std::mem::take(&mut self.level1);
        let mut level2 = std::mem::take(&mut self.level2);
        level1.sort_by_key(|l| std::cmp::Reverse(l.size));
        level2.sort_by_key(|l| std::cmp::Reverse(l.size));
        for label in &level1 {
            self.label(frame, &mut taken, label, 1);
        }
        for label in &level2 {
            self.label(frame, &mut taken, label, 2);
        }
        taken
    }

    fn label(&self, frame: &mut Frame, taken: &mut [u16], label: &LabelRect, depth: u32) {
        let (x0, y0, x1, y1) = label.px;
        let (row0, row1) = (y0.div_ceil(2), y1 / 2); // rows row0..row1 lie fully inside
        if row1 <= row0 {
            return;
        }
        let cols = x1 - x0;
        let pad_left = usize::from(cols >= 5);
        let pad_right = usize::from(cols >= 6);
        let avail = cols - pad_left - pad_right;
        let x = x0 + pad_left;
        let row_count = row1 - row0;
        let scene = self.scene;
        let name = scene.display_name(label.node);
        let size = scene.format_size(label.size);
        let name_size = format!("{name} {size}");

        let mut lines: Vec<String> = Vec::new();
        if depth == 1 {
            if avail < 5 {
                return;
            }
            if row_count >= 2 {
                lines.push(truncate(&name, avail));
                let with_pct = format!("{size} {}%", scene.percent(label.size));
                if width(&with_pct) <= avail {
                    lines.push(with_pct);
                } else if width(&size) <= avail {
                    lines.push(size);
                }
            } else if width(&name_size) <= avail {
                lines.push(name_size);
            } else {
                lines.push(truncate(&name, avail));
            }
        } else {
            if avail < 8 || row_count * avail < 24 {
                return;
            }
            if width(&name_size) <= avail {
                lines.push(name_size);
            } else {
                let cut = truncate(&name, avail);
                if width(&cut) - 1 < 4 {
                    return;
                }
                lines.push(cut);
            }
        }

        let mut from = row0;
        for line in lines {
            let w = width(&line);
            let Some(row) =
                (from..row1).find(|&r| (x..x + w).all(|c| taken[r * frame.width() + c] == NONE))
            else {
                return;
            };
            // The label's own background stays; its text is dark or light for contrast.
            let bgs: Vec<Rgb> = (x..x + w).map(|c| self.cell_bg(c, row)).collect();
            #[allow(clippy::cast_precision_loss)]
            let lum = bgs.iter().map(|c| c.luminance()).sum::<f64>() / bgs.len().max(1) as f64;
            let fg = if lum > 120.0 {
                Rgb(15, 15, 15)
            } else {
                Rgb(250, 250, 250)
            };
            let mut style = Style::fg(fg);
            if depth == 1 {
                style = style.bold();
            }
            frame.put_str(x, row, &line, w, style);
            for (i, c) in (x..x + w).enumerate() {
                let cell = frame.cell_mut(c, row);
                cell.style.bg = Some(bgs[i]);
                taken[row * frame.width() + c] = label.top;
            }
            from = row + 1;
        }
    }

    /// The background a label keeps in a cell: the average of its two pixels.
    fn cell_bg(&self, col: usize, row: usize) -> Rgb {
        let upper = self.color[2 * row * self.width + col];
        let lower = self.color[(2 * row + 1) * self.width + col];
        upper.average(lower)
    }
}

fn top_color(top: u16) -> Rgb {
    if top >= REST {
        OTHER
    } else {
        item_color(usize::from(top))
    }
}

fn clamp_px(px: (usize, usize, usize, usize), w: usize, h: usize) -> (usize, usize, usize, usize) {
    (px.0.min(w), px.1.min(h), px.2.min(w), px.3.min(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_tile_is_lit_from_the_upper_left() {
        // One tile over a 10 × 10 canvas: brightest toward the upper left of center.
        let s = add_ridge([0.0; 4], Rect::new(0.0, 0.0, 10.0, 10.0), ridge_height(0));
        let center = shade(&s, 5.0, 5.0);
        // At the center the normal points straight up: cos = Lz.
        assert!((center - (0.40 + 0.75 * 10.0 / 10.099_504_938_362_077)).abs() < 1e-12);
        assert!(shade(&s, 2.0, 2.0) > shade(&s, 8.0, 8.0));
        assert_eq!(lit(Rgb(200, 100, 0), 2.0), Rgb(255, 200, 0));
        assert_eq!(lit(Rgb(200, 100, 0), 0.4), Rgb(80, 40, 0));
    }

    use crate::render::scene::{ColorMode, Scene};
    use crate::scan::synthetic::{build, file};
    use crate::scan::tree::{SizeMode, Tree};
    use proptest::prelude::*;

    proptest! {
        /// Every pixel is painted, and each top-level item covers about its share of the canvas:
        /// within one pixel per edge of its bounding box.
        #[test]
        fn pixels_follow_sizes(sizes in prop::collection::vec(1u64..1_000_000, 1..30),
                               w in 4usize..120, h in 2usize..40) {
            let items = sizes
                .iter()
                .enumerate()
                .map(|(i, &s)| file(&format!("f{i}"), s * 4096))
                .collect();
            let tree = build("r", items, SizeMode::Disk);
            let scene = Scene::new(&tree, Tree::ROOT, ColorMode::Top, false);
            let map = render(&scene, w, h, None);
            prop_assert!(map.hits.iter().all(|hit| hit.top != NONE));

            let kids = scene.children(Tree::ROOT);
            #[allow(clippy::cast_precision_loss)]
            let total = kids.iter().map(|k| k.1).sum::<u64>() as f64;
            let ph = 2 * h;
            for (i, &(_, size)) in kids.iter().enumerate() {
                let top = u16::try_from(i).unwrap();
                let (mut count, mut x0, mut y0, mut x1, mut y1) = (0usize, w, ph, 0, 0);
                for (p, hit) in map.hits.iter().enumerate() {
                    if hit.top == top {
                        count += 1;
                        let (x, y) = (p % w, p / w);
                        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                    }
                }
                if count == 0 {
                    continue; // lumped into the rest tile
                }
                #[allow(clippy::cast_precision_loss)]
                let want = size as f64 / total * (w * ph) as f64;
                #[allow(clippy::cast_precision_loss)]
                let slack = ((x1 - x0) + (y1 - y0) + 1) as f64;
                #[allow(clippy::cast_precision_loss)]
                let got = count as f64;
                prop_assert!((got - want).abs() <= slack, "item {i}: {got} pixels, want {want}");
            }
        }
    }

    #[test]
    fn ridge_heights_shrink_by_level() {
        assert!((ridge_height(0) - 0.7).abs() < 1e-12);
        assert!((ridge_height(2) - 0.7 * 0.85 * 0.85).abs() < 1e-12);
    }
}
