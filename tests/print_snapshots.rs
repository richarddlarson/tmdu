//! Print-mode snapshots on a fixed synthetic tree (spec 18 §5): the exact text, with escape
//! sequences made visible as `␛`. Review changes with `cargo insta review` (or by reading the
//! `.snap.new` files); never accept them blindly.

use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use tmdu::print::{MapStyle, PrintOptions, compose};
use tmdu::render::frame::Depth;
use tmdu::render::scene::{ColorMode, Scene};
use tmdu::scan::Summary;
use tmdu::scan::tree::{SizeMode, Tree};

mod common;
use common::{home, mac_home};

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

/// Privacy-blocked folders are counted on their own in the header, labeled in the list, and a
/// short note says where `--help` explains them; at 40 columns the note wraps (D-060).
#[test]
fn privacy_blocked_folders() {
    let tree = mac_home();
    let mut pictures = Vec::new();
    for width in [80, 40] {
        let scene = Scene::new(&tree, Tree::ROOT, ColorMode::Top, false);
        let options = PrintOptions {
            width,
            map_height: 8,
            top: 12,
            style: MapStyle::List,
            color_by: ColorMode::Top,
            depth: Depth::None,
            box_depth: 1,
            shaded_depth: None,
            si: false,
        };
        let frame = compose(&scene, &summary(), &options);
        let mut out = Vec::new();
        frame.write(&mut out, Depth::None).unwrap();
        pictures.push(String::from_utf8(out).unwrap());
    }
    insta::assert_snapshot!(pictures.join("\n"));
}
