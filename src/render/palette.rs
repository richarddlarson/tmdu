//! Colors (spec 10 §7, §9): the palette, the fixed colors, and conversion to the terminal's depth.

/// A 24-bit color. Everything inside the renderer is 24-bit; conversion happens at write time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Each channel scaled by `num / den`, rounded down (the seams of spec 10 §3).
    #[must_use]
    pub fn scale(self, num: u16, den: u16) -> Rgb {
        let f = |c: u8| u8::try_from(u16::from(c) * num / den).unwrap_or(u8::MAX);
        Rgb(f(self.0), f(self.1), f(self.2))
    }

    /// Luminance, `0.299r + 0.587g + 0.114b` (spec 10 §4).
    pub fn luminance(self) -> f64 {
        0.299 * f64::from(self.0) + 0.587 * f64::from(self.1) + 0.114 * f64::from(self.2)
    }

    /// The average of two colors, per channel, rounded down.
    #[must_use]
    pub fn average(self, other: Rgb) -> Rgb {
        let f = |a: u8, b: u8| {
            u8::try_from(u16::midpoint(u16::from(a), u16::from(b))).unwrap_or(u8::MAX)
        };
        Rgb(f(self.0, other.0), f(self.1, other.1), f(self.2, other.2))
    }

    /// The nearest color of the 256-color palette (spec 10 §9, D-047): the closest of the 6×6×6
    /// cube, whose levels are 0, 95, 135, 175, 215, 255 in every common terminal; for nearly
    /// neutral colors, the 24-step gray ramp (8, 18, …, 238) when it is nearer. Tinted colors
    /// never turn gray, so dim tiles keep their hue.
    pub fn to_256(self) -> u8 {
        const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
        let level = |c: u8| -> usize {
            match c {
                0..48 => 0,
                48..115 => 1,
                _ => usize::from(c - 35) / 40,
            }
        };
        let dist = |a: Rgb, b: Rgb| {
            let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
            d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)
        };
        let (r, g, b) = (level(self.0), level(self.1), level(self.2));
        let cube = Rgb(LEVELS[r], LEVELS[g], LEVELS[b]);
        let cube_index = 16 + 36 * r + 6 * g + b;
        // The gray ramp step nearest the average.
        let avg = (u16::from(self.0) + u16::from(self.1) + u16::from(self.2)) / 3;
        let step = usize::from(avg.saturating_sub(3) / 10).min(23);
        let gray_level = u8::try_from(8 + 10 * step).unwrap_or(u8::MAX);
        let gray = Rgb(gray_level, gray_level, gray_level);
        let spread = self.0.max(self.1).max(self.2) - self.0.min(self.1).min(self.2);
        let index = if spread < 24 && dist(self, gray) < dist(self, cube) {
            232 + step
        } else {
            cube_index
        };
        u8::try_from(index).unwrap_or(u8::MAX)
    }
}

/// Top-level items 1 to 12, and the 12 largest extensions in extension mode.
pub const PALETTE: [Rgb; 12] = [
    Rgb(66, 133, 244),  // blue
    Rgb(234, 67, 53),   // red
    Rgb(52, 168, 83),   // green
    Rgb(251, 188, 5),   // yellow
    Rgb(155, 89, 182),  // purple
    Rgb(0, 172, 193),   // cyan
    Rgb(255, 112, 67),  // orange
    Rgb(233, 30, 140),  // pink
    Rgb(124, 179, 66),  // lime
    Rgb(92, 107, 192),  // indigo
    Rgb(161, 125, 110), // brown
    Rgb(38, 166, 154),  // teal
];

/// Items beyond the twelfth, rest tiles, and unlisted extensions.
pub const OTHER: Rgb = Rgb(150, 150, 150);
/// Pixels no tile covers.
pub const EMPTY: Rgb = Rgb(28, 28, 28);

/// The palette color of item `index`, or `OTHER` past the twelfth.
pub fn item_color(index: usize) -> Rgb {
    PALETTE.get(index).copied().unwrap_or(OTHER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_256_color() {
        assert_eq!(Rgb(0, 0, 0).to_256(), 16);
        assert_eq!(Rgb(255, 255, 255).to_256(), 231);
        assert_eq!(Rgb(255, 0, 0).to_256(), 196);
        // Cube levels: 66 → 95 (1), 133 → 135 (2), 244 → 255 (5).
        assert_eq!(Rgb(66, 133, 244).to_256(), 16 + 36 + 12 + 5);
        // Level boundaries: 47 → 0, 48 → 95; 114 → 95, 115 → 135; 234 → 215, 235 → 255.
        assert_eq!(Rgb(47, 48, 255).to_256(), 16 + 6 + 5);
        assert_eq!(Rgb(114, 115, 234).to_256(), 16 + 36 + 12 + 4);
        assert_eq!(Rgb(0, 0, 235).to_256(), 16 + 5);
        // Grays take the finer gray ramp: 28 → 28 (step 2), 150 → 148 (step 14).
        assert_eq!(Rgb(28, 28, 28).to_256(), 234);
        assert_eq!(Rgb(150, 150, 150).to_256(), 246);
    }

    #[test]
    fn scaling_and_luminance() {
        assert_eq!(Rgb(255, 100, 1).scale(2, 3), Rgb(170, 66, 0));
        assert_eq!(Rgb(255, 100, 1).scale(2, 5), Rgb(102, 40, 0));
        assert!((Rgb(255, 255, 255).luminance() - 255.0).abs() < 1e-9);
        assert_eq!(Rgb(10, 20, 31).average(Rgb(20, 30, 40)), Rgb(15, 25, 35));
        assert_eq!(item_color(0), PALETTE[0]);
        assert_eq!(item_color(12), OTHER);
    }
}
