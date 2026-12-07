//! The squarified layout (spec 10 §1): every rectangle stays inside the area it was given, and
//! together they fill it. The first four bytes are the area's width and height; every further
//! two bytes are one item's size.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tmdu::render::squarify::{Rect, squarify};

fuzz_target!(|data: &[u8]| {
    let [w0, w1, h0, h1, rest @ ..] = data else {
        return;
    };
    let w = f64::from(u16::from_le_bytes([*w0, *w1]) % 2048);
    let h = f64::from(u16::from_le_bytes([*h0, *h1]) % 2048);
    let mut sizes: Vec<f64> = rest
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| f64::from(u16::from_le_bytes(*c)))
        .collect();
    sizes.sort_by(|a, b| b.total_cmp(a));

    let area = Rect::new(1.0, 2.0, 1.0 + w, 2.0 + h);
    let rects = squarify(&sizes, area);
    assert_eq!(rects.len(), sizes.len());

    let eps = 1e-6 * (1.0 + w + h);
    let mut covered = 0.0;
    for r in &rects {
        assert!(
            [r.x0, r.y0, r.x1, r.y1].iter().all(|v| v.is_finite()),
            "{r:?}"
        );
        assert!(
            r.x0 <= r.x1 + eps && r.y0 <= r.y1 + eps,
            "{r:?} is inside out"
        );
        assert!(
            r.x0 >= area.x0 - eps
                && r.y0 >= area.y0 - eps
                && r.x1 <= area.x1 + eps
                && r.y1 <= area.y1 + eps,
            "{r:?} is outside {area:?}"
        );
        covered += r.w() * r.h();
    }
    if sizes.first().is_some_and(|&s| s > 0.0) {
        let whole = w * h;
        assert!(
            (covered - whole).abs() <= 1e-6 * (1.0 + whole),
            "{covered} of {whole} covered"
        );
    }
});
