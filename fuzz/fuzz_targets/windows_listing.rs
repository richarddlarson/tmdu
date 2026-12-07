//! The Windows directory-information parser (spec 09, `scan/dirinfo.rs`) on arbitrary bytes, in
//! both record layouts; each name must survive the trip through WTF-8, the stored form.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tmdu::scan::{dirinfo, names};

fuzz_target!(|data: &[u8]| {
    for class in [dirinfo::Class::Extd, dirinfo::Class::Both] {
        for entry in dirinfo::entries(data, class) {
            let Ok(info) = entry else {
                break;
            };
            let _ = info.is_dot();
            let _ = dirinfo::kind(info.attributes, info.reparse_tag);
            let _ = dirinfo::flags(info.attributes);
            let stored = names::wtf8_from_wide(info.name.iter().copied());
            assert_eq!(names::wide_from_wtf8(&stored), info.name);
        }
    }
});
