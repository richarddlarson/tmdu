//! The synthetic home folder shared by the snapshot tests (spec 18 §5), shaped like the mockups in
//! `spec/img`.

#![allow(dead_code)] // Each test crate uses its own part.

use tmdu::scan::backend::Flags;
use tmdu::scan::synthetic::{Item, build, build_partial, dir, file, flagged_dir};
use tmdu::scan::tree::{SizeMode, Tree};

const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;

/// The items of the home folder.
pub fn home_items() -> Vec<Item> {
    let many = |prefix: &str, n: u64, size: u64| -> Vec<_> {
        (0..n)
            .map(|i| file(&format!("{prefix}-{i:03}.jpg"), size + i * 1000))
            .collect()
    };
    vec![
        dir(
            "Videos",
            vec![
                file("family-reunion-2026.mov", 14 * GIB),
                file("drone-coastline.mp4", 9 * GIB),
                dir("wedding-raw", many("clip", 20, 350 * MIB)),
                dir("clips", many("c", 30, 170 * MIB)),
                file("timelapse-city.mp4", 3 * GIB),
                file("school-play.mp4", 2 * GIB),
            ],
        ),
        dir(
            "Photos",
            vec![
                dir("2026", many("img", 40, 550 * MIB)),
                dir("2025", many("img", 30, 360 * MIB)),
                dir("2024", many("img", 20, 320 * MIB)),
            ],
        ),
        dir(
            "Projects",
            vec![
                dir("ml-experiments", vec![file("weights.bin", 5 * GIB)]),
                dir("game-engine", vec![file("assets.pak", 2 * GIB)]),
            ],
        ),
        dir(
            "Games",
            vec![file("space-sim.pak", 6 * GIB), file("save.dat", GIB)],
        ),
        dir("Downloads", vec![file("os-installer.iso", 7 * GIB)]),
        file("backup-2026-11.tar.zst", 5 * GIB),
        dir("Music", vec![dir("albums", many("track", 50, 90 * MIB))]),
        dir(".local", vec![dir("share", vec![file("data.db", 4 * GIB)])]),
        dir(
            ".cache",
            vec![dir("browser", vec![file("cache.bin", 3 * GIB)])],
        ),
        dir(
            "Documents",
            vec![file("taxes.pdf", 400 * MIB), file("写真メモ.txt", 29 * MIB)],
        ),
        flagged_dir("locked", vec![], Flags::UNREADABLE),
        file(".bashrc", 3000),
        file("notes.md", 12_000),
    ]
}

/// The home folder, scanned completely.
pub fn home(mode: SizeMode) -> Tree {
    build("alex", home_items(), mode)
}

/// The home folder after the scan's first `records` directory records.
pub fn home_partial(records: usize) -> Tree {
    build_partial("alex", home_items(), SizeMode::Disk, records)
}

/// A Mac home folder where privacy protection blocked two folders and permissions a third
/// (spec 08 §3, D-060).
pub fn mac_home() -> Tree {
    let blocked = Flags::UNREADABLE | Flags::PRIVACY;
    build(
        "alex",
        vec![
            dir("Documents", vec![file("taxes.pdf", 400 * MIB)]),
            dir("Pictures", vec![file("trip.heic", 3 * GIB)]),
            flagged_dir("Mail", vec![], blocked),
            flagged_dir("Messages", vec![], blocked),
            flagged_dir("locked", vec![], Flags::UNREADABLE),
            file("notes.md", 12_000),
        ],
        SizeMode::Disk,
    )
}
