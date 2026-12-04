//! The frame: a grid of cells, each with a grapheme, colors, and bold, and its serialization to
//! ANSI text (spec 10 intro, §9).

use std::io::{self, Write};

use unicode_segmentation::UnicodeSegmentation;

use super::palette::Rgb;
use super::text::grapheme_width;

/// What a cell shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    /// A grapheme that is one character.
    Char(char),
    /// A longer grapheme cluster, stored in the frame's cluster list.
    Cluster(u32),
    /// The second cell of a wide grapheme, which the cell before it draws.
    Continuation,
}

/// How a cell is drawn. `None` is the terminal's default color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Style {
    pub fg: Option<Rgb>,
    pub bg: Option<Rgb>,
    pub bold: bool,
}

impl Style {
    pub const PLAIN: Style = Style {
        fg: None,
        bg: None,
        bold: false,
    };

    pub fn fg(color: Rgb) -> Style {
        Style {
            fg: Some(color),
            ..Style::PLAIN
        }
    }

    #[must_use]
    pub fn on(self, bg: Rgb) -> Style {
        Style {
            bg: Some(bg),
            ..self
        }
    }

    #[must_use]
    pub fn bold(self) -> Style {
        Style { bold: true, ..self }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub glyph: Glyph,
    pub style: Style,
}

impl Cell {
    pub const BLANK: Cell = Cell {
        glyph: Glyph::Char(' '),
        style: Style::PLAIN,
    };
}

/// How many colors the output may use (spec 12 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    TrueColor,
    Ansi256,
    /// No escape sequences at all: plain text.
    None,
}

/// A grid of cells.
#[derive(Debug, Clone)]
pub struct Frame {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    clusters: Vec<String>,
}

impl Frame {
    pub fn new(width: usize, height: usize) -> Frame {
        Frame {
            width,
            height,
            cells: vec![Cell::BLANK; width * height],
            clusters: Vec::new(),
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn cell(&self, x: usize, y: usize) -> &Cell {
        &self.cells[y * self.width + x]
    }

    pub fn cell_mut(&mut self, x: usize, y: usize) -> &mut Cell {
        &mut self.cells[y * self.width + x]
    }

    /// Sets one cell to a one-character glyph.
    pub fn set(&mut self, x: usize, y: usize, c: char, style: Style) {
        if x < self.width && y < self.height {
            *self.cell_mut(x, y) = Cell {
                glyph: Glyph::Char(c),
                style,
            };
        }
    }

    /// Fills a row segment with one character.
    pub fn fill(&mut self, x: usize, y: usize, len: usize, c: char, style: Style) {
        for i in x..(x + len).min(self.width) {
            self.set(i, y, c, style);
        }
    }

    /// Writes already-sanitized text at `(x, y)`, using at most `max` cells and never past the
    /// right edge. A wide grapheme that would be split at the limit becomes a space (spec 10 §8);
    /// zero-width graphemes are dropped. Returns the number of cells used.
    pub fn put_str(&mut self, x: usize, y: usize, text: &str, max: usize, style: Style) -> usize {
        if y >= self.height {
            return 0;
        }
        let limit = max.min(self.width.saturating_sub(x));
        let mut used = 0;
        for g in text.graphemes(true) {
            let w = grapheme_width(g);
            if w == 0 {
                continue;
            }
            if used + w > limit {
                if used < limit {
                    self.set(x + used, y, ' ', style);
                    used += 1;
                }
                break;
            }
            let mut chars = g.chars();
            let glyph = if let (Some(c), None) = (chars.next(), chars.next()) {
                Glyph::Char(c)
            } else {
                self.clusters.push(g.to_owned());
                Glyph::Cluster(u32::try_from(self.clusters.len() - 1).unwrap_or(u32::MAX))
            };
            *self.cell_mut(x + used, y) = Cell { glyph, style };
            if w == 2 {
                *self.cell_mut(x + used + 1, y) = Cell {
                    glyph: Glyph::Continuation,
                    style,
                };
            }
            used += w;
        }
        used
    }

    /// Copies `src` into this frame with its top left corner at `(x, y)`, clipped at the edges.
    pub fn blit(&mut self, src: &Frame, x: usize, y: usize) {
        for sy in 0..src.height.min(self.height.saturating_sub(y)) {
            for sx in 0..src.width.min(self.width.saturating_sub(x)) {
                let mut cell = *src.cell(sx, sy);
                if let Glyph::Cluster(i) = cell.glyph {
                    self.clusters.push(src.clusters[i as usize].clone());
                    cell.glyph =
                        Glyph::Cluster(u32::try_from(self.clusters.len() - 1).unwrap_or(u32::MAX));
                }
                *self.cell_mut(x + sx, y + sy) = cell;
            }
        }
    }

    /// The text of one row, without styles or trailing spaces (for tests and plain output).
    pub fn row_text(&self, y: usize) -> String {
        let mut out = String::new();
        for x in 0..self.width {
            self.push_glyph(&mut out, self.cell(x, y).glyph);
        }
        out.truncate(out.trim_end_matches(' ').len());
        out
    }

    fn push_glyph(&self, out: &mut String, glyph: Glyph) {
        match glyph {
            Glyph::Char(c) => out.push(c),
            Glyph::Cluster(i) => out.push_str(&self.clusters[i as usize]),
            Glyph::Continuation => {}
        }
    }

    /// Writes the frame as lines of text, each ended by `\n`, with the fewest SGR sequences: one
    /// only where the style changes, ignoring a space's foreground and bold (spec 10 §9). Trailing
    /// unstyled spaces are left out. With `Depth::None` no escape sequence is written at all.
    pub fn write(&self, out: &mut impl Write, depth: Depth) -> io::Result<()> {
        let mut line = String::new();
        for y in 0..self.height {
            line.clear();
            self.push_row(&mut line, y, depth, false);
            line.push('\n');
            out.write_all(line.as_bytes())?;
        }
        Ok(())
    }

    /// Row `y` as the terminal receives it, without a line ending, ending with a reset if it set a
    /// style. With `Depth::None` only bold is written, and only when `bold_without_color` is set
    /// (the explorer marks its selection that way, D-050).
    pub fn row_ansi(&self, y: usize, depth: Depth, bold_without_color: bool) -> String {
        let mut line = String::new();
        self.push_row(&mut line, y, depth, bold_without_color);
        line
    }

    fn push_row(&self, line: &mut String, y: usize, depth: Depth, bold_without_color: bool) {
        let row = &self.cells[y * self.width..(y + 1) * self.width];
        let colors = depth != Depth::None;
        let end = row
            .iter()
            .rposition(|cell| {
                let plain_space =
                    cell.glyph == Glyph::Char(' ') && (!colors || cell.style.bg.is_none());
                !plain_space
            })
            .map_or(0, |i| i + 1);
        let mut current = TermStyle::default();
        for cell in &row[..end] {
            if colors || bold_without_color {
                let mut want = if colors {
                    TermStyle::of(cell.style, depth)
                } else {
                    TermStyle {
                        bold: cell.style.bold,
                        ..TermStyle::default()
                    }
                };
                if cell.glyph == Glyph::Char(' ') {
                    want.fg = current.fg;
                    want.bold = current.bold;
                }
                if want != current {
                    sgr(line, current, want);
                    current = want;
                }
            }
            self.push_glyph(line, cell.glyph);
        }
        if current != TermStyle::default() {
            line.push_str("\x1b[0m");
        }
    }
}

/// A color as the terminal receives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TermColor {
    Rgb(Rgb),
    Index(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct TermStyle {
    fg: Option<TermColor>,
    bg: Option<TermColor>,
    bold: bool,
}

impl TermStyle {
    fn of(style: Style, depth: Depth) -> TermStyle {
        let convert = |c: Option<Rgb>| {
            c.map(|rgb| match depth {
                Depth::Ansi256 => TermColor::Index(rgb.to_256()),
                _ => TermColor::Rgb(rgb),
            })
        };
        TermStyle {
            fg: convert(style.fg),
            bg: convert(style.bg),
            bold: style.bold,
        }
    }
}

/// Appends the SGR sequence that changes `from` to `to`: only the parts that differ, or a reset
/// followed by what is set when something must be turned off.
fn sgr(out: &mut String, from: TermStyle, to: TermStyle) {
    use std::fmt::Write as _;
    let off = (from.bold && !to.bold)
        || (from.fg.is_some() && to.fg.is_none())
        || (from.bg.is_some() && to.bg.is_none());
    let base = if off { TermStyle::default() } else { from };
    let mut params: Vec<String> = Vec::new();
    if off {
        params.push("0".to_owned());
    }
    if to.bold && !base.bold {
        params.push("1".to_owned());
    }
    for (layer, want, have) in [(38, to.fg, base.fg), (48, to.bg, base.bg)] {
        if want != have {
            match want {
                Some(TermColor::Rgb(Rgb(r, g, b))) => params.push(format!("{layer};2;{r};{g};{b}")),
                Some(TermColor::Index(i)) => params.push(format!("{layer};5;{i}")),
                None => {}
            }
        }
    }
    let _ = write!(out, "\x1b[{}m", params.join(";"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(frame: &Frame, depth: Depth) -> String {
        let mut out = Vec::new();
        frame.write(&mut out, depth).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn plain_text_has_no_escapes_and_no_trailing_spaces() {
        let mut f = Frame::new(10, 2);
        f.put_str(0, 0, "ab", 10, Style::fg(Rgb(1, 2, 3)).bold());
        f.fill(0, 1, 10, ' ', Style::PLAIN.on(Rgb(9, 9, 9)));
        assert_eq!(written(&f, Depth::None), "ab\n\n");
    }

    #[test]
    fn styles_change_only_where_needed() {
        let red = Rgb(255, 0, 0);
        let mut f = Frame::new(6, 1);
        f.put_str(0, 0, "ab", 6, Style::fg(red));
        // A space with only a different foreground doesn't change the style.
        f.set(2, 0, ' ', Style::fg(Rgb(0, 0, 255)));
        f.put_str(3, 0, "c", 6, Style::fg(red).bold());
        f.put_str(4, 0, "d", 6, Style::fg(red));
        assert_eq!(
            written(&f, Depth::TrueColor),
            "\x1b[38;2;255;0;0mab \x1b[1mc\x1b[0;38;2;255;0;0md\x1b[0m\n"
        );
        assert_eq!(
            written(&f, Depth::Ansi256),
            "\x1b[38;5;196mab \x1b[1mc\x1b[0;38;5;196md\x1b[0m\n"
        );
    }

    #[test]
    fn wide_graphemes_take_two_cells_and_are_never_split() {
        let mut f = Frame::new(5, 1);
        assert_eq!(f.put_str(0, 0, "写真x", 3, Style::PLAIN), 3);
        assert_eq!(f.row_text(0), "写");
        assert_eq!(f.cell(1, 0).glyph, Glyph::Continuation);
        let mut g = Frame::new(4, 1);
        g.put_str(0, 0, "e\u{301}👨‍👩‍👧z", 4, Style::PLAIN);
        assert_eq!(g.row_text(0), "e\u{301}👨‍👩‍👧z");
        assert_eq!(written(&g, Depth::TrueColor), "e\u{301}👨‍👩‍👧z\n");
    }
}
