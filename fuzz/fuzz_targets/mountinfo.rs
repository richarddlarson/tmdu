//! The Linux `/proc/self/mountinfo` parsers (spec 07, `scan/mounts.rs`) on arbitrary text.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tmdu::scan::mounts;

fuzz_target!(|data: &[u8]| {
    let _ = mounts::parse_mountinfo(data);
    let _ = mounts::parse_mount_ids(data);
});
