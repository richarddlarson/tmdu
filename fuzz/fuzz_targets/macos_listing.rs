//! The macOS `getattrlistbulk` buffer parser (spec 08, `scan/attrbuf.rs`), on arbitrary bytes.
//! The first byte is the entry count the call reported; the rest is the buffer.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tmdu::scan::attrbuf;

fuzz_target!(|data: &[u8]| {
    let Some((&count, buf)) = data.split_first() else {
        return;
    };
    for entry in attrbuf::entries(buf, usize::from(count)) {
        let Ok(info) = entry else {
            break;
        };
        let _ = info.name();
        let _ = info.kind();
        let _ = info.regular_file();
    }
});
