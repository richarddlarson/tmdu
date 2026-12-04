//! The squarified treemap layout (Bruls, Huizing, and van Wijk), spec 10 §1.

/// A rectangle by its edges, in floating point. Storing edges rather than a size means neighbors
/// share exactly the same value for their common edge, so rounding gives both the same pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    pub fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect { x0, y0, x1, y1 }
    }

    pub fn w(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn h(&self) -> f64 {
        self.y1 - self.y0
    }

    /// The pixels the rectangle covers, `[round(x0), round(x1)) × [round(y0), round(y1))`, as
    /// `(x0, y0, x1, y1)`. Coordinates are clamped at 0.
    pub fn pixels(&self) -> (usize, usize, usize, usize) {
        (px(self.x0), px(self.y0), px(self.x1), px(self.y1))
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped at 0; screens are small.
fn px(v: f64) -> usize {
    v.round().max(0.0) as usize
}

/// Lays out `sizes` (sorted descending; zero sizes allowed only at the end) in `rect`. Returns one
/// rectangle per size, in the same order. Zero-size items, and every item when the rectangle or
/// the total is empty, get an empty rectangle.
pub fn squarify(sizes: &[f64], rect: Rect) -> Vec<Rect> {
    let n = sizes.iter().take_while(|&&s| s > 0.0).count();
    let total: f64 = sizes[..n].iter().sum();
    let mut out = Vec::with_capacity(sizes.len());
    if n == 0 || total <= 0.0 || rect.w() <= 0.0 || rect.h() <= 0.0 {
        out.resize(sizes.len(), Rect::new(rect.x0, rect.y0, rect.x0, rect.y0));
        return out;
    }
    let scale = rect.w() * rect.h() / total;
    let area = |i: usize| sizes[i] * scale;

    let mut r = rect;
    let mut i = 0;
    while i < n {
        // Grow the row while its worst aspect ratio does not get worse.
        let side = r.w().min(r.h());
        let mut sum = area(i);
        let mut end = i + 1;
        let mut worst_now = worst(side, area(i), area(i), sum);
        while end < n {
            let next_sum = sum + area(end);
            let next = worst(side, area(i), area(end), next_sum);
            if next > worst_now {
                break;
            }
            worst_now = next;
            sum = next_sum;
            end += 1;
        }

        let last_row = end == n;
        if r.w() >= r.h() {
            // A column at the left, items stacked top to bottom.
            let x1 = if last_row { r.x1 } else { r.x0 + sum / r.h() };
            let mut y = r.y0;
            for k in i..end {
                let y_next = if k + 1 == end {
                    r.y1
                } else {
                    y + r.h() * area(k) / sum
                };
                out.push(Rect::new(r.x0, y, x1, y_next));
                y = y_next;
            }
            r.x0 = x1;
        } else {
            // A row at the top, items left to right.
            let y1 = if last_row { r.y1 } else { r.y0 + sum / r.w() };
            let mut x = r.x0;
            for k in i..end {
                let x_next = if k + 1 == end {
                    r.x1
                } else {
                    x + r.w() * area(k) / sum
                };
                out.push(Rect::new(x, r.y0, x_next, y1));
                x = x_next;
            }
            r.y0 = y1;
        }
        i = end;
    }
    out.resize(sizes.len(), Rect::new(r.x1, r.y1, r.x1, r.y1));
    out
}

/// The worst aspect ratio of a row: `max(side² × largest / sum², sum² / (side² × smallest))`.
fn worst(side: f64, largest: f64, smallest: f64, sum: f64) -> f64 {
    let (s2, sum2) = (side * side, sum * sum);
    (s2 * largest / sum2).max(sum2 / (s2 * smallest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn known_layout() {
        // The example of the original paper: 6×4 with areas 6, 6, 4, 3, 2, 2, 1.
        let sizes = [6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0];
        let rects = squarify(&sizes, Rect::new(0.0, 0.0, 6.0, 4.0));
        let close = |a: Rect, b: (f64, f64, f64, f64)| {
            (a.x0 - b.0).abs() < 1e-9
                && (a.y0 - b.1).abs() < 1e-9
                && (a.x1 - b.2).abs() < 1e-9
                && (a.y1 - b.3).abs() < 1e-9
        };
        assert!(close(rects[0], (0.0, 0.0, 3.0, 2.0)), "{:?}", rects[0]);
        assert!(close(rects[1], (0.0, 2.0, 3.0, 4.0)), "{:?}", rects[1]);
        assert!(close(
            rects[2],
            (3.0, 0.0, 4.714_285_714_285_714, 7.0 / 3.0)
        ));
        assert!(close(
            rects[3],
            (4.714_285_714_285_714, 0.0, 6.0, 7.0 / 3.0)
        ));
        // The rest fill the bottom right, 3 × 5/3.
        let rest: f64 = rects[4..].iter().map(|r| r.w() * r.h()).sum();
        assert!((rest - 5.0).abs() < 1e-9);
    }

    #[test]
    fn edge_cases() {
        let one = squarify(&[5.0], Rect::new(1.0, 2.0, 11.0, 4.0));
        assert_eq!(one, [Rect::new(1.0, 2.0, 11.0, 4.0)]);
        let equal = squarify(&[1.0; 4], Rect::new(0.0, 0.0, 4.0, 4.0));
        for r in &equal {
            assert!((r.w() * r.h() - 4.0).abs() < 1e-9);
        }
        let empty = squarify(&[3.0, 1.0], Rect::new(0.0, 0.0, 0.0, 5.0));
        assert!(empty.iter().all(|r| r.w() == 0.0 && r.h() == 0.0));
        let zeros = squarify(&[3.0, 0.0], Rect::new(0.0, 0.0, 4.0, 4.0));
        assert_eq!(zeros[0], Rect::new(0.0, 0.0, 4.0, 4.0));
        assert_eq!(zeros[1].w() * zeros[1].h(), 0.0);
        assert_eq!(squarify(&[], Rect::new(0.0, 0.0, 1.0, 1.0)), []);
    }

    fn sizes() -> impl Strategy<Value = Vec<f64>> {
        prop::collection::vec(1u32..1_000_000, 1..60).prop_map(|mut v| {
            v.sort_unstable_by(|a, b| b.cmp(a));
            v.into_iter().map(f64::from).collect()
        })
    }

    proptest! {
        #[test]
        fn tiles_cover_the_rectangle_exactly(sizes in sizes(), w in 1u32..300, h in 1u32..200) {
            let (w, h) = (f64::from(w), f64::from(h));
            let rects = squarify(&sizes, Rect::new(0.0, 0.0, w, h));
            prop_assert_eq!(rects.len(), sizes.len());
            // Every pixel is covered by exactly one rounded tile.
            let (pw, ph) = (px(w), px(h));
            let mut cover = vec![0u8; pw * ph];
            for r in &rects {
                let (x0, y0, x1, y1) = r.pixels();
                for y in y0..y1 {
                    for x in x0..x1 {
                        cover[y * pw + x] += 1;
                    }
                }
            }
            prop_assert!(cover.iter().all(|&c| c == 1));
            // Areas are proportional to sizes (before rounding).
            let total: f64 = sizes.iter().sum();
            for (r, s) in rects.iter().zip(&sizes) {
                let want = s / total * w * h;
                prop_assert!((r.w() * r.h() - want).abs() <= 1e-6 * w * h);
            }
            // Deterministic.
            prop_assert_eq!(squarify(&sizes, Rect::new(0.0, 0.0, w, h)), rects);
        }
    }
}
