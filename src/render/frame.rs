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

    /// The grapheme a cell shows; empty for the second cell of a wide grapheme (for the website's
    /// demo, spec 19 §3).
    pub fn grapheme(&self, x: usize, y: usize) -> String {
        let mut out = String::new();
        self.push_glyph(&mut out, self.cell(x, y).glyph);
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
        let end = self.row_end(y, depth);
        let mut current = TermStyle::default();
        for x in 0..end {
            self.push_cell(line, &mut current, x, y, depth, bold_without_color);
        }
        if current != TermStyle::default() {
            line.push_str("\x1b[0m");
        }
    }

    /// Where row `y`'s content ends: the cells after it are spaces with no background, which the
    /// terminal shows as empty.
    fn row_end(&self, y: usize, depth: Depth) -> usize {
        let row = &self.cells[y * self.width..(y + 1) * self.width];
        row.iter()
            .rposition(|cell| !is_empty(cell, depth))
            .map_or(0, |i| i + 1)
    }

    /// Appends cell `(x, y)`, preceded by the SGR sequence that changes the terminal's style from
    /// `current` to the cell's. A space's foreground and bold don't show, so they are left as they
    /// are.
    fn push_cell(
        &self,
        out: &mut String,
        current: &mut TermStyle,
        x: usize,
        y: usize,
        depth: Depth,
        bold_without_color: bool,
    ) {
        let cell = self.cell(x, y);
        let mut want = TermStyle::of(cell.style, depth, bold_without_color);
        if cell.glyph == Glyph::Char(' ') {
            want.fg = current.fg;
            want.bold = current.bold;
        }
        if want != *current {
            sgr(out, *current, want);
            *current = want;
        }
        self.push_glyph(out, cell.glyph);
    }

    /// What changes a screen showing `previous` into this frame (spec 10 §9, D-072): only the cells
    /// that look different, in runs, each run placed with a cursor move. A run that reaches the
    /// row's empty end finishes with an erase to the end of the line. Cells a few apart are joined
    /// into one run, since a cursor move costs as much as writing them. A wide grapheme is always
    /// written whole. `previous` of another size, or `None`, means a blank screen. Ends with the
    /// style reset; writes nothing if nothing changed.
    pub fn update_ansi(
        &self,
        previous: Option<&Frame>,
        depth: Depth,
        bold_without_color: bool,
        out: &mut String,
    ) {
        use std::fmt::Write as _;
        let previous = previous.filter(|p| p.width == self.width && p.height == self.height);
        let mut current = TermStyle::default();
        let mut changed = vec![false; self.width];
        for y in 0..self.height {
            for (x, flag) in changed.iter_mut().enumerate() {
                *flag = match previous {
                    Some(p) => !self.looks_same(p, x, y, depth, bold_without_color),
                    None => !is_empty(self.cell(x, y), depth),
                };
            }
            let continuation = |x: usize| {
                self.cell(x, y).glyph == Glyph::Continuation
                    || previous.is_some_and(|p| p.cell(x, y).glyph == Glyph::Continuation)
            };
            for x in 1..self.width {
                if changed[x - 1] && continuation(x) {
                    changed[x] = true;
                }
            }
            for x in (1..self.width).rev() {
                if changed[x] && continuation(x) {
                    changed[x - 1] = true;
                }
            }

            let end = self.row_end(y, depth);
            let mut x = 0;
            while x < self.width {
                if !changed[x] {
                    x += 1;
                    continue;
                }
                let start = x;
                let mut stop = x + 1;
                for (i, &flag) in changed.iter().enumerate().skip(x + 1) {
                    if flag {
                        stop = i + 1;
                    } else if i - stop >= JOIN {
                        break;
                    }
                }
                let _ = write!(out, "\x1b[{};{}H", y + 1, start + 1);
                for i in start..stop.min(end) {
                    self.push_cell(out, &mut current, i, y, depth, bold_without_color);
                }
                if stop > end {
                    // The rest of the row is empty: erase it with no colors set.
                    if current != TermStyle::default() {
                        out.push_str("\x1b[0m");
                        current = TermStyle::default();
                    }
                    out.push_str("\x1b[K");
                    break;
                }
                x = stop;
            }
        }
        if current != TermStyle::default() {
            out.push_str("\x1b[0m");
        }
    }

    /// Whether cell `(x, y)` looks the same here and in `other`: the same grapheme, and the same
    /// colors and bold as the terminal shows them (a space shows only its background).
    fn looks_same(
        &self,
        other: &Frame,
        x: usize,
        y: usize,
        depth: Depth,
        bold_without_color: bool,
    ) -> bool {
        let (here, there) = (self.cell(x, y), other.cell(x, y));
        let glyphs = match (here.glyph, there.glyph) {
            (Glyph::Cluster(i), Glyph::Cluster(j)) => {
                self.clusters[i as usize] == other.clusters[j as usize]
            }
            (mine, theirs) => mine == theirs,
        };
        glyphs
            && TermStyle::shown(here, depth, bold_without_color)
                == TermStyle::shown(there, depth, bold_without_color)
    }
}

/// Cells this many apart or closer are written as one run: a cursor move costs about as much.
const JOIN: usize = 4;

/// A space with no background: the terminal shows it as an empty cell.
fn is_empty(cell: &Cell, depth: Depth) -> bool {
    cell.glyph == Glyph::Char(' ') && (depth == Depth::None || cell.style.bg.is_none())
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
    /// The style as written at `depth`. With no color only bold is kept, and only when
    /// `bold_without_color` is set.
    fn of(style: Style, depth: Depth, bold_without_color: bool) -> TermStyle {
        if depth == Depth::None {
            return TermStyle {
                bold: style.bold && bold_without_color,
                ..TermStyle::default()
            };
        }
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

    /// The style as it shows: a space shows only its background.
    fn shown(cell: &Cell, depth: Depth, bold_without_color: bool) -> TermStyle {
        let style = TermStyle::of(cell.style, depth, bold_without_color);
        if cell.glyph == Glyph::Char(' ') {
            TermStyle {
                bg: style.bg,
                ..TermStyle::default()
            }
        } else {
            style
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
    use proptest::prelude::*;

    use super::*;

    fn written(frame: &Frame, depth: Depth) -> String {
        let mut out = Vec::new();
        frame.write(&mut out, depth).unwrap();
        String::from_utf8(out).unwrap()
    }

    /// A terminal that understands what `update_ansi` writes: cursor moves, SGR, erase to the end
    /// of the line (which fills with the current background, as most terminals do). Each cell holds
    /// its grapheme (empty for the second half of a wide one) and its style as shown.
    struct Vt {
        width: usize,
        cells: Vec<(String, TermStyle)>,
        x: usize,
        y: usize,
        style: TermStyle,
    }

    impl Vt {
        fn new(width: usize, height: usize) -> Vt {
            Vt {
                width,
                cells: vec![(" ".to_owned(), TermStyle::default()); width * height],
                x: 0,
                y: 0,
                style: TermStyle::default(),
            }
        }

        fn put(&mut self, g: &str, style: TermStyle) {
            assert!(self.x < self.width, "writing past the right edge");
            self.cells[self.y * self.width + self.x] = (g.to_owned(), style);
        }

        fn apply(&mut self, text: &str) {
            let mut rest = text;
            while !rest.is_empty() {
                if let Some(seq) = rest.strip_prefix("\x1b[") {
                    let end = seq.find(|c: char| c.is_ascii_alphabetic()).unwrap();
                    let (params, cmd) = (&seq[..end], &seq[end..=end]);
                    match cmd {
                        "H" => {
                            let (row, col) = params.split_once(';').unwrap();
                            self.y = row.parse::<usize>().unwrap() - 1;
                            self.x = col.parse::<usize>().unwrap() - 1;
                        }
                        "K" => {
                            assert_eq!(params, "");
                            let bg = TermStyle {
                                bg: self.style.bg,
                                ..TermStyle::default()
                            };
                            for x in self.x..self.width {
                                self.cells[self.y * self.width + x] = (" ".to_owned(), bg);
                            }
                        }
                        "m" => self.sgr(params),
                        _ => panic!("unexpected sequence {cmd}"),
                    }
                    rest = &seq[end + 1..];
                    continue;
                }
                let g = rest.graphemes(true).next().unwrap();
                let shown = if g == " " {
                    TermStyle {
                        bg: self.style.bg,
                        ..TermStyle::default()
                    }
                } else {
                    self.style
                };
                self.put(g, shown);
                self.x += 1;
                if grapheme_width(g) == 2 {
                    self.put("", TermStyle::default());
                    self.x += 1;
                }
                rest = &rest[g.len()..];
            }
        }

        fn sgr(&mut self, params: &str) {
            let p: Vec<u8> = params
                .split(';')
                .map(|n| n.parse::<u8>().unwrap())
                .collect();
            let mut i = 0;
            while i < p.len() {
                match p[i] {
                    0 => self.style = TermStyle::default(),
                    1 => self.style.bold = true,
                    layer @ (38 | 48) => {
                        let color = if p[i + 1] == 2 {
                            i += 4;
                            TermColor::Rgb(Rgb(p[i - 2], p[i - 1], p[i]))
                        } else {
                            i += 2;
                            TermColor::Index(p[i])
                        };
                        if layer == 38 {
                            self.style.fg = Some(color);
                        } else {
                            self.style.bg = Some(color);
                        }
                    }
                    n => panic!("unexpected SGR {n}"),
                }
                i += 1;
            }
        }

        /// What the terminal should show for `frame`.
        fn expected(frame: &Frame, depth: Depth) -> Vec<(String, TermStyle)> {
            let mut cells = Vec::new();
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    let cell = frame.cell(x, y);
                    let mut g = String::new();
                    frame.push_glyph(&mut g, cell.glyph);
                    let style = if cell.glyph == Glyph::Continuation {
                        TermStyle::default()
                    } else {
                        TermStyle::shown(cell, depth, true)
                    };
                    cells.push((g, style));
                }
            }
            cells
        }
    }

    /// Updates `vt` from `previous` to `frame` and checks the result, returning what was written.
    fn update(vt: &mut Vt, previous: Option<&Frame>, frame: &Frame, depth: Depth) -> String {
        let mut out = String::new();
        frame.update_ansi(previous, depth, true, &mut out);
        vt.apply(&out);
        assert_eq!(vt.style, TermStyle::default(), "the style is left reset");
        assert_eq!(vt.cells, Vt::expected(frame, depth));
        out
    }

    /// A frame from a list of `(x, y, text, style)`: text from a small set that includes wide and
    /// multi-character graphemes.
    fn frame_of(width: usize, height: usize, puts: &[(usize, usize, usize, usize)]) -> Frame {
        const TEXTS: [&str; 6] = [" ", "ab", "\u{2580}\u{2580}", "写真", "e\u{301}", "    "];
        let colors = [
            None,
            Some(Rgb(200, 30, 30)),
            Some(Rgb(201, 31, 31)),
            Some(Rgb(0, 0, 0)),
        ];
        let mut f = Frame::new(width, height);
        for &(x, y, t, s) in puts {
            let style = Style {
                fg: colors[s % 4],
                bg: colors[(s / 4) % 4],
                bold: s / 16 % 2 == 1,
            };
            f.put_str(x % width, y % height, TEXTS[t % TEXTS.len()], width, style);
        }
        // Writing over half of a wide grapheme leaves the other half alone; blank it, as the views
        // never draw that way.
        for y in 0..height {
            for x in 0..width {
                let mut g = String::new();
                f.push_glyph(&mut g, f.cell(x, y).glyph);
                let lead = grapheme_width(&g) == 2;
                let next = (x + 1 < width).then(|| f.cell(x + 1, y).glyph);
                let orphan = match f.cell(x, y).glyph {
                    Glyph::Continuation => {
                        x == 0 || {
                            let mut h = String::new();
                            f.push_glyph(&mut h, f.cell(x - 1, y).glyph);
                            grapheme_width(&h) != 2
                        }
                    }
                    _ => lead && next != Some(Glyph::Continuation),
                };
                if orphan {
                    f.set(x, y, ' ', Style::PLAIN);
                }
            }
        }
        f
    }

    fn puts() -> impl Strategy<Value = Vec<(usize, usize, usize, usize)>> {
        prop::collection::vec((0..40usize, 0..5usize, 0..6usize, 0..32usize), 0..40)
    }

    proptest! {
        /// Whatever the two frames, the update turns the first into the second on the terminal.
        #[test]
        fn updates_turn_one_frame_into_the_next(a in puts(), b in puts(), c in puts()) {
            for depth in [Depth::TrueColor, Depth::Ansi256, Depth::None] {
                let (fa, fb, fc) = (frame_of(17, 5, &a), frame_of(17, 5, &b), frame_of(17, 5, &c));
                let mut vt = Vt::new(17, 5);
                update(&mut vt, None, &fa, depth);
                update(&mut vt, Some(&fa), &fb, depth);
                update(&mut vt, Some(&fb), &fc, depth);
            }
        }
    }

    #[test]
    fn updates_write_only_what_changed() {
        let red = Style::fg(Rgb(255, 0, 0)).on(Rgb(0, 0, 90));
        let mut a = Frame::new(40, 3);
        a.fill(0, 1, 40, '\u{2580}', red);
        a.put_str(0, 0, "title", 40, Style::PLAIN);
        let mut vt = Vt::new(40, 3);
        update(&mut vt, None, &a, Depth::TrueColor);
        assert_eq!(update(&mut vt, Some(&a), &a, Depth::TrueColor), "");

        // One cell, and two close together, each written as one run.
        let mut b = a.clone();
        b.set(30, 1, 'x', red);
        assert_eq!(
            update(&mut vt, Some(&a), &b, Depth::TrueColor),
            "\x1b[2;31H\x1b[38;2;255;0;0;48;2;0;0;90mx\x1b[0m"
        );
        let mut c = b.clone();
        c.set(2, 1, 'y', red);
        c.set(6, 1, 'y', red);
        assert_eq!(
            update(&mut vt, Some(&b), &c, Depth::TrueColor),
            "\x1b[2;3H\x1b[38;2;255;0;0;48;2;0;0;90my\u{2580}\u{2580}\u{2580}y\x1b[0m"
        );

        // Shorter text ends with an erase, after resetting the colors.
        let mut d = c.clone();
        d.fill(0, 0, 5, ' ', Style::PLAIN);
        d.put_str(0, 0, "tit", 40, Style::PLAIN.on(Rgb(1, 2, 3)));
        assert_eq!(
            update(&mut vt, Some(&c), &d, Depth::TrueColor),
            "\x1b[1;1H\x1b[48;2;1;2;3mtit\x1b[0m\x1b[K"
        );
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
