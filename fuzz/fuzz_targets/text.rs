//! File names reaching the terminal (spec 10 §8, D-032): decoding, sanitizing, truncating, and
//! wrapping arbitrary bytes. The first byte is the width to fit; the rest is the name.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tmdu::render::text;

fuzz_target!(|data: &[u8]| {
    let Some((&max, name)) = data.split_first() else {
        return;
    };
    let max = usize::from(max);

    let (decoded, lossy) = text::decode_name(name);
    assert_eq!(lossy, std::str::from_utf8(name).is_err());

    let safe = text::sanitize_name(name);
    assert!(
        !safe.chars().any(text::is_unsafe_char),
        "unsafe character in {safe:?}"
    );
    assert_eq!(safe, text::sanitize_str(&decoded));

    let cut = text::truncate(&safe, max);
    assert!(text::width(&cut) <= max, "{cut:?} is wider than {max}");
    let cut = text::truncate_left(&safe, max);
    assert!(text::width(&cut) <= max, "{cut:?} is wider than {max}");
    for line in text::wrap(&safe, max) {
        assert!(text::width(&line) <= max, "{line:?} is wider than {max}");
    }
});
