//! The bar list (spec 10 §6, D-018): one row per item with a swatch, name, size, percent, a bar
//! in eighths of a cell, and a count.

use super::frame::{Frame, Style};
use super::palette::Rgb;
use super::text::{format_size, truncate, width};

/// One row of the list.
#[derive(Debug, Clone)]
pub struct Row {
    /// Display text, already sanitized (folders end with `/`).
    pub name: String,
    pub size: u64,
    pub color: Rgb,
    /// `"1,234 files"`, `unreadable`, or empty.
    pub count: String,
}

const TRACK: Rgb = Rgb(45, 45, 45);
const PERCENT: Rgb = Rgb(170, 170, 170);
const COUNT: Rgb = Rgb(140, 140, 140);
const EIGHTHS: [char; 7] = ['▏', '▎', '▍', '▌', '▋', '▊', '▉'];

/// Column widths for a given terminal width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Columns {
    pub name: usize,
    pub bar: usize,
    /// 0 when the count column is dropped.
    pub count: usize,
}

const SWATCH: usize = 2;
const SIZE: usize = 10;
const PCT: usize = 7;

/// Fits the columns to `total_width` (spec 10 §6): the name column is as wide as the longest
/// name, capped at 40 and at least 8, and narrows to keep a bar of 12; the count column is dropped
/// when not even a bar of 4 fits.
pub fn columns(rows: &[Row], total_width: usize) -> Columns {
    let longest = rows.iter().map(|r| width(&r.name)).max().unwrap_or(0);
    let widest_count = rows.iter().map(|r| width(&r.count)).max().unwrap_or(0);
    let mut name = longest.clamp(8, 40);
    let mut count = if widest_count > 0 {
        1 + widest_count
    } else {
        0
    };
    let bar =
        |name: usize, count: usize| total_width.saturating_sub(SWATCH + name + SIZE + PCT + count);
    // The width missing for a bar of 12, if any, comes out of the name.
    let deficit = (SWATCH + name + SIZE + PCT + count + 12).saturating_sub(total_width);
    name = name.saturating_sub(deficit).max(8);
    if bar(name, count) < 4 {
        count = 0;
    }
    Columns {
        name,
        bar: bar(name, count),
        count,
    }
}

/// The bar for `fraction` of `cells` cells, in eighths: full blocks, then one partial block.
pub fn bar(fraction: f64, cells: usize) -> String {
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let eighths = (fraction.clamp(0.0, 1.0) * cells as f64 * 8.0).round() as usize;
    let mut out = "█".repeat(eighths / 8);
    if !eighths.is_multiple_of(8) {
        out.push(EIGHTHS[eighths % 8 - 1]);
    }
    out
}

/// Draws `rows` as a list `total_width` wide. Percentages and bars are of `total`.
pub fn render(rows: &[Row], total: u64, total_width: usize, si: bool, color: bool) -> Frame {
    let cols = columns(rows, total_width);
    let mut frame = Frame::new(total_width, rows.len());
    let paint = |style: Style| if color { style } else { Style::PLAIN };
    for (y, row) in rows.iter().enumerate() {
        let mut x = 0;
        if color {
            frame.set(0, y, '█', Style::fg(row.color));
        }
        x += SWATCH;
        frame.put_str(
            x,
            y,
            &truncate(&row.name, cols.name),
            cols.name,
            Style::PLAIN,
        );
        x += cols.name;

        let size = format_size(row.size, si);
        let size_text = format!(" {size:>9}");
        frame.put_str(x, y, &size_text, SIZE, Style::PLAIN);
        x += SIZE;

        #[allow(clippy::cast_precision_loss)]
        let fraction = if total == 0 {
            0.0
        } else {
            row.size as f64 / total as f64
        };
        frame.put_str(
            x,
            y,
            &format!(" {:5.1}%", fraction * 100.0),
            PCT,
            paint(Style::fg(PERCENT)),
        );
        x += PCT;

        // One blank column separates the percent from the bar.
        x += 1;
        let bar_cells = cols.bar.saturating_sub(1);
        let filled = bar(fraction, bar_cells);
        let used = frame.put_str(
            x,
            y,
            &filled,
            bar_cells,
            paint(Style::fg(row.color).on(TRACK)),
        );
        if color {
            frame.fill(x + used, y, bar_cells - used, ' ', Style::PLAIN.on(TRACK));
        } else {
            frame.fill(x + used, y, bar_cells - used, '·', Style::PLAIN);
        }
        x += bar_cells;

        if cols.count > 0 && !row.count.is_empty() {
            let text = format!("{:>w$}", row.count, w = cols.count);
            frame.put_str(x, y, &text, cols.count, paint(Style::fg(COUNT)));
        }
    }
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_at_every_eighth() {
        assert_eq!(bar(0.0, 10), "");
        assert_eq!(bar(1.0 / 80.0, 10), "▏");
        assert_eq!(bar(2.0 / 80.0, 10), "▎");
        assert_eq!(bar(3.0 / 80.0, 10), "▍");
        assert_eq!(bar(4.0 / 80.0, 10), "▌");
        assert_eq!(bar(5.0 / 80.0, 10), "▋");
        assert_eq!(bar(6.0 / 80.0, 10), "▊");
        assert_eq!(bar(7.0 / 80.0, 10), "▉");
        assert_eq!(bar(8.0 / 80.0, 10), "█");
        assert_eq!(bar(0.5, 10), "█████");
        assert_eq!(bar(1.0, 10), "██████████");
        assert_eq!(bar(2.0, 3), "███");
    }

    fn row(name: &str, count: &str) -> Row {
        Row {
            name: name.to_owned(),
            size: 1,
            color: Rgb(1, 1, 1),
            count: count.to_owned(),
        }
    }

    #[test]
    fn columns_narrow_the_name_then_drop_the_count() {
        let rows = [row("a-rather-long-folder-name/", "1,234 files")];
        // 2 + 26 + 10 + 7 + 12 = 57 for the rest: plenty of bar.
        assert_eq!(
            columns(&rows, 100),
            Columns {
                name: 26,
                bar: 43,
                count: 12
            }
        );
        // At 60 the bar would be 3: the name narrows to keep 12.
        assert_eq!(
            columns(&rows, 60),
            Columns {
                name: 17,
                bar: 12,
                count: 12
            }
        );
        // At 40 even the shortest name leaves no bar of 4: the count goes.
        assert_eq!(
            columns(&rows, 40),
            Columns {
                name: 8,
                bar: 13,
                count: 0
            }
        );
        let short = [row("a/", "")];
        assert_eq!(
            columns(&short, 80),
            Columns {
                name: 8,
                bar: 53,
                count: 0
            }
        );
    }
}
