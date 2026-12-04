//! Print-mode snapshots on a fixed synthetic tree (spec 18 §5): the exact text, with escape
//! sequences made visible as `␛`. Review changes with `cargo insta review` (or by reading the
//! `.snap.new` files); never accept them blindly.

use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use tmdu::print::{MapStyle, PrintOptions, compose};
use tmdu::render::frame::Depth;
use tmdu::render::scene::{ColorMode, Scene};
use tmdu::scan::Summary;
use tmdu::scan::backend::Flags;
use tmdu::scan::synthetic::{build, dir, file, flagged_dir};
use tmdu::scan::tree::{SizeMode, Tree};

const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;

/// A home folder shaped like the mockups in spec/img.
fn home(mode: SizeMode) -> Tree {
    let many = |prefix: &str, n: u64, size: u64| -> Vec<_> {
        (0..n)
            .map(|i| file(&format!("{prefix}-{i:03}.jpg"), size + i * 1000))
            .collect()
    };
    build(
        "alex",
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
        ],
        mode,
    )
}

fn summary() -> Summary {
    Summary {
        root: PathBuf::from("/home/alex"),
        started: UNIX_EPOCH,
        elapsed: Duration::from_millis(1234),
        backend: "portable",
        threads: 1,
    }
}

struct Case {
    width: usize,
    height: usize,
    style: MapStyle,
    depth: Depth,
    color: ColorMode,
    box_depth: u8,
    si: bool,
}

const BASE: Case = Case {
    width: 80,
    height: 24,
    style: MapStyle::Boxes,
    depth: Depth::None,
    color: ColorMode::Top,
    box_depth: 1,
    si: false,
};

fn picture(case: &Case) -> String {
    let tree = home(SizeMode::Disk);
    let scene = Scene::new(&tree, Tree::ROOT, case.color, case.si);
    let options = PrintOptions {
        width: case.width,
        map_height: case.height,
        top: 12,
        style: case.style,
        color_by: case.color,
        depth: case.depth,
        box_depth: case.box_depth,
        shaded_depth: None,
        si: case.si,
    };
    let frame = compose(&scene, &summary(), &options);
    let mut out = Vec::new();
    frame.write(&mut out, case.depth).unwrap();
    String::from_utf8(out).unwrap().replace('\x1b', "␛")
}

#[test]
fn boxes_plain_at_every_size() {
    for (width, height) in [(40, 12), (80, 24), (120, 40), (200, 60)] {
        let text = picture(&Case {
            width,
            height,
            ..BASE
        });
        insta::assert_snapshot!(format!("boxes_plain_{width}x{height}"), text);
    }
}

#[test]
fn boxes_nested() {
    for box_depth in [2, 3] {
        let text = picture(&Case {
            width: 120,
            height: 40,
            box_depth,
            ..BASE
        });
        insta::assert_snapshot!(format!("boxes_depth_{box_depth}"), text);
    }
}

#[test]
fn boxes_in_color() {
    insta::assert_snapshot!(picture(&Case {
        depth: Depth::TrueColor,
        box_depth: 2,
        ..BASE
    }));
}

#[test]
fn list_only() {
    insta::assert_snapshot!(picture(&Case {
        style: MapStyle::List,
        ..BASE
    }));
    insta::assert_snapshot!(
        "list_only_si",
        picture(&Case {
            style: MapStyle::List,
            si: true,
            ..BASE
        })
    );
}

#[test]
fn shaded_truecolor() {
    for (width, height) in [(40, 12), (80, 24)] {
        let text = picture(&Case {
            width,
            height,
            style: MapStyle::Shaded,
            depth: Depth::TrueColor,
            ..BASE
        });
        insta::assert_snapshot!(format!("shaded_truecolor_{width}x{height}"), text);
    }
}

#[test]
fn shaded_256() {
    insta::assert_snapshot!(picture(&Case {
        style: MapStyle::Shaded,
        depth: Depth::Ansi256,
        ..BASE
    }));
}

#[test]
fn shaded_by_extension() {
    insta::assert_snapshot!(picture(&Case {
        style: MapStyle::Shaded,
        depth: Depth::TrueColor,
        color: ColorMode::Ext,
        ..BASE
    }));
}

#[test]
fn boxes_by_extension_plain() {
    insta::assert_snapshot!(picture(&Case {
        color: ColorMode::Ext,
        ..BASE
    }));
}

#[test]
fn json_of_the_same_tree() {
    let tree = home(SizeMode::Disk);
    let mut out = Vec::new();
    tmdu::json::write(&mut out, &tree, &summary(), Some(1)).unwrap();
    insta::assert_snapshot!(String::from_utf8(out).unwrap());
}
