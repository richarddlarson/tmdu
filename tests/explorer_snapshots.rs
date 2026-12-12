//! Explorer frames from `view::compose` after scripted keys and mouse actions (spec 18 §5), on the
//! synthetic home folder. Most snapshots are the plain text, which shows the structure; a few keep
//! the escape sequences (as `␛`) to pin down colors, dimming, and selection.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use tmdu::app::input::Action;
use tmdu::app::state::{MapStyle, Settings, State, View};
use tmdu::app::view::{MapCache, compose, target};
use tmdu::render::frame::{Depth, Frame};
use tmdu::render::scene::ColorMode;
use tmdu::scan::tree::{SizeMode, Tree};
use tmdu::term::clipboard::Route;

mod common;
use common::{home, home_partial, mac_home};

fn settings(depth: Depth) -> Settings {
    Settings {
        style: if depth == Depth::None {
            MapStyle::Boxes
        } else {
            MapStyle::Shaded
        },
        color_by: ColorMode::Top,
        view: View::MapAndList,
        box_depth: 1,
        shaded_depth: None,
        si: false,
        depth,
    }
}

/// A finished scan of the home folder.
fn explorer(depth: Depth) -> State {
    let mut state = State::new(
        home(SizeMode::Disk),
        PathBuf::from("/home/alex"),
        settings(depth),
    );
    state.scanning = false;
    state.elapsed = Duration::from_millis(1234);
    state
}

/// Draws the state, keeping the list scroll and page size as the event loop does.
fn draw(state: &mut State, cache: &mut MapCache, width: usize, height: usize) -> Frame {
    let screen = compose(state, cache, width, height, Instant::now());
    state.list_top = screen.geometry.list_first;
    state.page = screen.geometry.list.map_or(1, |l| l.1.max(1));
    screen.frame
}

/// Paths are shown in the platform's form (spec 12 §6); snapshots use `/` so they are the same
/// everywhere. Nothing else in these frames contains a backslash.
fn row(frame: &Frame, y: usize) -> String {
    frame.row_text(y).replace('\\', "/")
}

fn plain(frame: &Frame) -> String {
    (0..frame.height())
        .map(|y| row(frame, y).trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

fn styled(frame: &Frame, depth: Depth) -> String {
    (0..frame.height())
        .map(|y| {
            frame
                .row_ansi(y, depth, true)
                .replace('\x1b', "␛")
                .replace('\\', "/")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn keys(state: &mut State, actions: &[Action]) {
    for &action in actions {
        state.key(action);
    }
}

#[test]
fn start() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    insta::assert_snapshot!(plain(&draw(&mut s, &mut cache, 80, 24)));
}

#[test]
fn selection_dims_the_other_items() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    keys(&mut s, &[Action::Down, Action::Down]);
    let frame = draw(&mut s, &mut cache, 60, 16);
    insta::assert_snapshot!(styled(&frame, Depth::TrueColor));
}

#[test]
fn drill_in_and_back() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    keys(&mut s, &[Action::Down, Action::Open]);
    let inside = plain(&draw(&mut s, &mut cache, 80, 24));
    keys(&mut s, &[Action::Back]);
    let back = plain(&draw(&mut s, &mut cache, 80, 24));
    insta::assert_snapshot!(format!("{inside}\n\n{back}"));
}

#[test]
fn messages() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    let mut lines = Vec::new();
    // Back from the start, a file, an unreadable folder, then the box-style-only keys.
    keys(&mut s, &[Action::Back]);
    lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    let names = |s: &State| -> Vec<String> {
        s.items()
            .iter()
            .map(|k| String::from_utf8_lossy(s.tree.name(k.0)).into_owned())
            .collect()
    };
    for name in ["backup-2026-11.tar.zst", "locked"] {
        let index = names(&s).iter().position(|n| n == name).unwrap();
        keys(&mut s, &[Action::First]);
        for _ in 0..index {
            s.key(Action::Down);
        }
        s.key(Action::Open);
        lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    }
    keys(&mut s, &[Action::MoreDepth]);
    lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    keys(&mut s, &[Action::SwitchStyle, Action::SwitchColor]);
    lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    insta::assert_snapshot!(lines.join("\n"));
}

#[test]
fn box_style_with_depth() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    keys(
        &mut s,
        &[Action::SwitchStyle, Action::MoreDepth, Action::MoreDepth],
    );
    let frame = draw(&mut s, &mut cache, 80, 24);
    insta::assert_snapshot!(plain(&frame));
}

#[test]
fn box_style_selection_in_color() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    keys(&mut s, &[Action::SwitchStyle, Action::Down]);
    let frame = draw(&mut s, &mut cache, 60, 16);
    insta::assert_snapshot!(styled(&frame, Depth::TrueColor));
}

#[test]
fn without_color() {
    let mut s = explorer(Depth::None);
    let mut cache = MapCache::default();
    keys(&mut s, &[Action::Down]);
    let frame = draw(&mut s, &mut cache, 80, 24);
    insta::assert_snapshot!(styled(&frame, Depth::None));
}

#[test]
fn by_extension_with_legend() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    keys(&mut s, &[Action::SwitchColor]);
    insta::assert_snapshot!(plain(&draw(&mut s, &mut cache, 80, 24)));
}

#[test]
fn views() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    keys(&mut s, &[Action::CycleView]);
    let map = plain(&draw(&mut s, &mut cache, 60, 16));
    keys(&mut s, &[Action::CycleView, Action::Last]);
    let list = plain(&draw(&mut s, &mut cache, 60, 16));
    insta::assert_snapshot!(format!("{map}\n\n{list}"));
}

#[test]
fn help_overlay() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    keys(&mut s, &[Action::Help]);
    insta::assert_snapshot!(plain(&draw(&mut s, &mut cache, 80, 30)));
}

/// `y` copies the full path of the item the status line describes, and the status line shows it,
/// shortened from the left, with the route it took (D-074, D-075). The event loop does the copy;
/// here it is pretended.
#[test]
fn copying_paths() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    let mut lines = Vec::new();
    s.key(Action::Copy);
    let selected = s.copy_request.take().unwrap();
    s.copied(Route::System, selected);
    lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    let screen = compose(&s, &mut cache, 80, 24, Instant::now());
    s.hover(target(&s, &cache, &screen.geometry, 40, 5));
    s.key(Action::Copy);
    let hovered = s.copy_request.take().unwrap();
    s.copied(Route::Terminal, hovered);
    lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    lines.push(row(&draw(&mut s, &mut cache, 50, 24), 22));
    s.key(Action::Copy);
    let again = s.copy_request.take().unwrap();
    s.copied(Route::Unconfirmed, again);
    lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    insta::assert_snapshot!(lines.join("\n"));
}

#[test]
fn hover_and_click() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    let screen = compose(&s, &mut cache, 80, 24, Instant::now());
    // Over the map, in the second-largest item (Photos, to the right of Videos).
    let over = target(&s, &cache, &screen.geometry, 40, 5);
    s.hover(over);
    let hovered = row(&draw(&mut s, &mut cache, 80, 24), 22);
    let now = Instant::now();
    s.click(over, now);
    let clicked = draw(&mut s, &mut cache, 80, 24);
    s.click(over, now + Duration::from_millis(200));
    let opened = row(&draw(&mut s, &mut cache, 80, 24), 0);
    insta::assert_snapshot!(format!("{hovered}\n{}\n{opened}", plain(&clicked)));
}

#[test]
fn small_terminals() {
    let mut s = explorer(Depth::TrueColor);
    let mut cache = MapCache::default();
    let too_small = plain(&draw(&mut s, &mut cache, 29, 8));
    let smallest = plain(&draw(&mut s, &mut cache, 30, 8));
    insta::assert_snapshot!(format!("{too_small}\n\n{smallest}"));
}

#[test]
fn while_scanning() {
    // The root and its first four folders have been listed; the rest are still pending.
    let mut s = State::new(
        home_partial(5),
        PathBuf::from("/home/alex"),
        settings(Depth::TrueColor),
    );
    s.scanning = true;
    s.elapsed = Duration::from_millis(1500);
    assert!(!s.tree.is_complete());
    assert!(s.tree.node(Tree::ROOT).files() > 0);
    let mut cache = MapCache::default();
    insta::assert_snapshot!(plain(&draw(&mut s, &mut cache, 80, 24)));
}

/// The end of a scan with privacy-blocked folders, one selected, and the overlay that opening it
/// shows (D-060).
#[test]
fn privacy_blocked_folders() {
    let mut s = State::new(
        mac_home(),
        PathBuf::from("/Users/alex"),
        settings(Depth::None),
    );
    s.elapsed = Duration::from_millis(1234);
    s.scan_finished();
    let mut cache = MapCache::default();
    let mut lines = vec![row(&draw(&mut s, &mut cache, 80, 24), 22)];
    let mail = s
        .items()
        .iter()
        .position(|k| s.tree.name(k.0) == b"Mail")
        .unwrap();
    keys(&mut s, &[Action::First]);
    for _ in 0..mail {
        s.key(Action::Down);
    }
    lines.push(row(&draw(&mut s, &mut cache, 80, 24), 22));
    s.key(Action::Open);
    let overlay = plain(&draw(&mut s, &mut cache, 80, 24));
    insta::assert_snapshot!(format!("{}\n\n{overlay}", lines.join("\n")));
}
