//! The explorer's state (spec 11 §4): where the user is, what is selected, and how the map is
//! drawn. Actions change it; `view::compose` draws it.

use std::borrow::Cow;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::input::Action;
use super::reveal::Shown;
use crate::render::frame::Depth;
use crate::render::scene::{ColorMode, sorted_children};
use crate::render::text::format_count;
use crate::scan::backend::{Flags, Kind};
use crate::scan::tree::{NodeId, SizeMode, Tree};
use crate::scan::{display_path, names};
use crate::term::clipboard::Route;

/// The map style in the explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapStyle {
    Shaded,
    Boxes,
}

/// What the body shows (`v` cycles).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    MapAndList,
    Map,
    List,
}

/// A box drawn over the explorer until the next key or click (D-060): the key help, or the
/// explanation of something the scan could not count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    Help,
    /// Why macOS kept the scan out of a folder and how to allow it (spec 08 §3).
    PrivacyBlocked,
}

/// What the pointer is over, resolved by `view::target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A map tile: its top-level item and the deepest item drawn there.
    Map { top: NodeId, deepest: NodeId },
    /// A list row's item.
    Row(NodeId),
    /// Nothing that can be selected (outlines, rest tiles, "+N more", the header).
    Nothing,
}

/// A path the user copied, shown in the status line until the next key or click (D-074).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copied {
    pub route: Route,
    pub path: String,
}

/// An item shown in the file manager, in the status line until the next key or click (D-079).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revealed {
    pub how: Shown,
    /// The full path, for display only.
    pub path: String,
}

/// Two clicks on the same item within this time open it (spec 11 §4, Mouse).
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// How the explorer starts, from the command line.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub style: MapStyle,
    pub color_by: ColorMode,
    pub view: View,
    pub box_depth: u8,
    pub shaded_depth: Option<u32>,
    pub si: bool,
    pub depth: Depth,
}

pub struct State {
    pub tree: Tree,
    /// The scan root for display.
    pub root: String,
    /// The scan root as an absolute path, links not resolved, for copying full paths.
    pub root_path: PathBuf,
    pub folder: NodeId,
    pub selected: Option<NodeId>,
    /// The folders above the current one, each with the selection it had.
    history: Vec<(NodeId, Option<NodeId>)>,
    pub style: MapStyle,
    pub color_by: ColorMode,
    pub box_depth: u8,
    pub shaded_depth: Option<u32>,
    pub view: View,
    pub si: bool,
    pub depth: Depth,
    pub overlay: Option<Overlay>,
    /// A short message for the status line, until the next key or click.
    pub message: Option<Cow<'static, str>>,
    /// The path last copied, until the next key or click.
    pub copied: Option<Copied>,
    /// A path to copy, taken by the event loop, which owns the terminal (D-074).
    pub copy_request: Option<String>,
    /// The item last shown in the file manager, until the next key or click.
    pub revealed: Option<Revealed>,
    /// A path to show in the file manager, taken by the event loop (D-079).
    pub reveal_request: Option<PathBuf>,
    /// The deepest item under the pointer, if it is over the map.
    pub hover: Option<NodeId>,
    /// Time since the scan started, and whether it has finished.
    pub elapsed: Duration,
    pub scanning: bool,
    /// The first list row shown, kept by the view so the selection stays visible.
    pub list_top: usize,
    /// List rows on screen, for `PgUp` and `PgDn`.
    pub page: usize,
    /// Bumped whenever the tree changes, so cached layouts know to follow.
    pub version: u64,
    last_click: Option<(NodeId, Instant)>,
}

impl State {
    pub fn new(tree: Tree, root: PathBuf, settings: Settings) -> State {
        let mut state = State {
            tree,
            root: display_path(&root),
            root_path: root,
            folder: Tree::ROOT,
            selected: None,
            history: Vec::new(),
            style: settings.style,
            color_by: settings.color_by,
            box_depth: settings.box_depth.clamp(1, 6),
            shaded_depth: settings.shaded_depth,
            view: settings.view,
            si: settings.si,
            depth: settings.depth,
            overlay: None,
            message: None,
            copied: None,
            copy_request: None,
            revealed: None,
            reveal_request: None,
            hover: None,
            elapsed: Duration::ZERO,
            scanning: true,
            list_top: 0,
            page: 1,
            version: 0,
            last_click: None,
        };
        if state.depth == Depth::None {
            state.style = MapStyle::Boxes;
        }
        if state.style == MapStyle::Boxes {
            state.color_by = ColorMode::Top;
        }
        state.settle();
        state
    }

    /// The current folder's items, largest first, with their sizes.
    pub fn items(&self) -> Vec<(NodeId, u64)> {
        sorted_children(&self.tree, self.folder)
    }

    /// The selected item's position in `items`.
    pub fn selected_index(&self, items: &[(NodeId, u64)]) -> Option<usize> {
        let selected = self.selected?;
        items.iter().position(|k| k.0 == selected)
    }

    /// Keeps the selection on an item of the current folder: the first one when there is none
    /// yet. The selection follows the item, not the row, as sizes change (spec 11 §4).
    pub fn settle(&mut self) {
        let kids = self.tree.children(self.folder);
        if self.selected.is_none_or(|s| !kids.contains(&s)) {
            self.selected = self.items().first().map(|k| k.0);
        }
    }

    /// Records that the scan finished. If macOS kept it out of any folders, the status line says
    /// how many (spec 08 §3, D-060).
    pub fn scan_finished(&mut self) {
        self.scanning = false;
        self.tree_changed();
        let n = self.tree.privacy_blocked();
        if n > 0 && self.message.is_none() && self.copied.is_none() && self.revealed.is_none() {
            let (folders, which) = if n == 1 {
                ("folder", "it")
            } else {
                ("folders", "one")
            };
            self.message = Some(
                format!(
                    "{} {folders} privacy blocked: open {which} to see why",
                    format_count(n)
                )
                .into(),
            );
        }
    }

    /// Records that the tree changed (scan records were merged).
    pub fn tree_changed(&mut self) {
        self.version += 1;
        self.settle();
    }

    /// Applies a key action. Returns true to quit.
    pub fn key(&mut self, action: Action) -> bool {
        if self.overlay.is_some() {
            // Any key closes the overlay.
            self.overlay = None;
            return false;
        }
        self.message = None;
        self.copied = None;
        self.revealed = None;
        match action {
            Action::Up => self.move_by(-1),
            Action::Down => self.move_by(1),
            Action::PageUp => self.move_by(-isize::try_from(self.page).unwrap_or(1)),
            Action::PageDown => self.move_by(isize::try_from(self.page).unwrap_or(1)),
            Action::First => self.move_to(0),
            Action::Last => self.move_to(usize::MAX),
            Action::Open => self.open(),
            Action::Back | Action::RightClick => self.back(),
            Action::SwitchStyle => self.switch_style(),
            Action::MoreDepth | Action::LessDepth => {
                if self.style == MapStyle::Boxes {
                    self.box_depth = if action == Action::MoreDepth {
                        (self.box_depth + 1).min(6)
                    } else {
                        self.box_depth.saturating_sub(1).max(1)
                    };
                } else {
                    self.message =
                        Some("+ and - set the box style's levels: press s for boxes".into());
                }
            }
            Action::SwitchColor => {
                if self.style == MapStyle::Boxes {
                    self.message =
                        Some("color by extension is for the shaded style: press s".into());
                } else {
                    self.color_by = match self.color_by {
                        ColorMode::Top => ColorMode::Ext,
                        ColorMode::Ext => ColorMode::Top,
                    };
                }
            }
            Action::SwitchSize => {
                let mode = match self.tree.size_mode() {
                    SizeMode::Disk => SizeMode::Apparent,
                    SizeMode::Apparent => SizeMode::Disk,
                };
                self.tree.set_size_mode(mode);
                self.version += 1;
                self.message = Some(
                    match mode {
                        SizeMode::Disk => "showing disk usage",
                        SizeMode::Apparent => "showing apparent sizes",
                    }
                    .into(),
                );
            }
            Action::CycleView => {
                self.view = match self.view {
                    View::MapAndList => View::Map,
                    View::Map => View::List,
                    View::List => View::MapAndList,
                };
            }
            Action::Copy => self.request_copy(),
            Action::Reveal => self.request_reveal(),
            Action::Help => self.overlay = Some(Overlay::Help),
            Action::Quit => return true,
            Action::OtherKey | Action::Hover { .. } | Action::Click { .. } | Action::Resize => {}
        }
        false
    }

    /// The pointer moved over `target`.
    pub fn hover(&mut self, target: Target) {
        self.hover = match target {
            Target::Map { deepest, .. } => Some(deepest),
            Target::Row(_) | Target::Nothing => None,
        };
    }

    /// A left click on `target` at `now`: selects its top-level item; a second click on the same
    /// item within 400 ms opens it.
    pub fn click(&mut self, target: Target, now: Instant) {
        if self.overlay.is_some() {
            return;
        }
        self.message = None;
        self.copied = None;
        self.revealed = None;
        self.hover(target);
        let item = match target {
            Target::Map { top, .. } => top,
            Target::Row(item) => item,
            Target::Nothing => {
                self.last_click = None;
                return;
            }
        };
        self.selected = Some(item);
        let double = self
            .last_click
            .is_some_and(|(last, at)| last == item && now.duration_since(at) <= DOUBLE_CLICK);
        if double {
            self.last_click = None;
            self.open();
        } else {
            self.last_click = Some((item, now));
        }
    }

    /// The item the status line describes: the one under the pointer, else the selected one.
    pub fn described(&self) -> Option<NodeId> {
        self.hover.or(self.selected)
    }

    /// The full path of `id`: the scan root's absolute path and the names below it.
    pub fn full_path(&self, id: NodeId) -> PathBuf {
        let mut names = Vec::new();
        let mut at = id;
        while let Some(parent) = self.tree.node(at).parent() {
            names.push(names::to_os(self.tree.name(at)));
            at = parent;
        }
        let mut path = self.root_path.clone();
        path.extend(names.iter().rev());
        path
    }

    /// Asks the event loop to copy the described item's full path, or says why it can't be: the
    /// clipboard holds text, and a path that isn't valid text, or holds control characters
    /// (which a paste could run as commands), would not come back as the same path (D-074).
    fn request_copy(&mut self) {
        let Some(id) = self.described() else {
            self.message = Some("nothing to copy".into());
            return;
        };
        let path = self.full_path(id);
        match path.to_str() {
            None => self.message = Some("can't copy: the path isn't valid text".into()),
            Some(text) if text.chars().any(char::is_control) => {
                self.message = Some("can't copy: the path has control characters".into());
            }
            Some(text) => self.copy_request = Some(text.to_owned()),
        }
    }

    /// Asks the event loop to show the described item in the file manager (D-079). Any path
    /// can be: it goes to the file manager as an argument or a URI, never through a shell.
    fn request_reveal(&mut self) {
        match self.described() {
            Some(id) => self.reveal_request = Some(self.full_path(id)),
            None => self.message = Some("nothing to show".into()),
        }
    }

    /// Records that `path` was shown in the file manager, for the status line.
    pub fn revealed(&mut self, how: Shown, path: &std::path::Path) {
        self.revealed = Some(Revealed {
            how,
            path: path.to_string_lossy().into_owned(),
        });
    }

    /// Records that `path` was copied by `route`, for the status line.
    pub fn copied(&mut self, route: Route, path: String) {
        self.copied = Some(Copied { route, path });
    }

    /// Moving the selection by key (or wheel) ends the hover, so the status line, `y`, and `o`
    /// follow the selection until the pointer moves again (D-080).
    fn move_by(&mut self, delta: isize) {
        self.hover = None;
        let items = self.items();
        if items.is_empty() {
            return;
        }
        let at = self.selected_index(&items).unwrap_or(0);
        let to = at.saturating_add_signed(delta).min(items.len() - 1);
        self.selected = Some(items[to].0);
    }

    fn move_to(&mut self, index: usize) {
        self.hover = None;
        let items = self.items();
        if let Some(last) = items.len().checked_sub(1) {
            self.selected = Some(items[index.min(last)].0);
        }
    }

    fn open(&mut self) {
        let Some(item) = self.selected else {
            return;
        };
        let node = self.tree.node(item);
        if node.kind() != Kind::Dir {
            self.message = Some("not a folder".into());
            return;
        }
        if node.flags().contains(Flags::PRIVACY) {
            self.overlay = Some(Overlay::PrivacyBlocked);
            return;
        }
        if node.flags().contains(Flags::UNREADABLE) {
            self.message = Some("unreadable folder".into());
            return;
        }
        if self.tree.children(item).is_empty() && !node.flags().contains(Flags::SCANNING) {
            self.message = Some("empty folder".into());
            return;
        }
        self.history.push((self.folder, self.selected));
        self.folder = item;
        self.selected = None;
        self.enter();
    }

    fn back(&mut self) {
        let Some((folder, selected)) = self.history.pop() else {
            self.message = Some("at the starting folder".into());
            return;
        };
        self.folder = folder;
        self.selected = selected;
        self.enter();
    }

    fn enter(&mut self) {
        self.hover = None;
        self.list_top = 0;
        self.last_click = None;
        self.settle();
    }

    fn switch_style(&mut self) {
        match self.style {
            MapStyle::Shaded => {
                self.style = MapStyle::Boxes;
                self.color_by = ColorMode::Top;
            }
            MapStyle::Boxes if self.depth == Depth::None => {
                self.message = Some("the shaded style needs a terminal with color".into());
            }
            MapStyle::Boxes => self.style = MapStyle::Shaded,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::synthetic::{build, dir, file, flagged_dir};

    fn state() -> State {
        let tree = build(
            "home",
            vec![
                dir(
                    "big",
                    vec![file("a.bin", 900_000), dir("inner", vec![file("b", 1000)])],
                ),
                file("mid.txt", 500_000),
                dir("empty", vec![]),
                flagged_dir("locked", vec![], Flags::UNREADABLE),
            ],
            SizeMode::Disk,
        );
        State::new(
            tree,
            PathBuf::from("/home"),
            Settings {
                style: MapStyle::Shaded,
                color_by: ColorMode::Top,
                view: View::MapAndList,
                box_depth: 1,
                shaded_depth: None,
                si: false,
                depth: Depth::TrueColor,
            },
        )
    }

    fn name(s: &State) -> String {
        String::from_utf8_lossy(s.tree.name(s.selected.unwrap())).into_owned()
    }

    #[test]
    fn selection_moves_and_stops_at_the_ends() {
        let mut s = state();
        assert_eq!(name(&s), "big");
        s.key(Action::Up);
        assert_eq!(name(&s), "big");
        s.key(Action::Down);
        assert_eq!(name(&s), "mid.txt");
        s.key(Action::Last);
        s.key(Action::Down);
        assert_eq!(s.selected_index(&s.items()), Some(3));
        s.key(Action::First);
        assert_eq!(name(&s), "big");
    }

    #[test]
    fn open_and_back_restore_the_selection() {
        let mut s = state();
        s.key(Action::Open);
        assert_eq!(String::from_utf8_lossy(s.tree.name(s.folder)), "big");
        assert_eq!(name(&s), "a.bin");
        s.key(Action::Open);
        assert_eq!(s.message.as_deref(), Some("not a folder"));
        s.key(Action::Back);
        assert_eq!(s.folder, Tree::ROOT);
        assert_eq!(name(&s), "big");
        s.key(Action::Back);
        assert_eq!(s.message.as_deref(), Some("at the starting folder"));
    }

    #[test]
    fn empty_and_unreadable_folders_do_not_open() {
        let mut s = state();
        for (folder, message) in [("empty", "empty folder"), ("locked", "unreadable folder")] {
            let id = s
                .items()
                .into_iter()
                .find(|k| s.tree.name(k.0) == folder.as_bytes())
                .unwrap()
                .0;
            s.selected = Some(id);
            s.key(Action::Open);
            assert_eq!(s.folder, Tree::ROOT);
            assert_eq!(s.message.as_deref(), Some(message));
        }
    }

    /// Opening a privacy-blocked folder explains it in an overlay, which any key closes; the end
    /// of the scan says how many there are (D-060).
    #[test]
    fn privacy_blocked_folders_explain_themselves() {
        let blocked = Flags::UNREADABLE | Flags::PRIVACY;
        let tree = build(
            "home",
            vec![
                file("notes.md", 1000),
                flagged_dir("Mail", vec![], blocked),
                flagged_dir("Messages", vec![], blocked),
            ],
            SizeMode::Disk,
        );
        let mut s = state();
        s.tree = tree;
        s.folder = Tree::ROOT;
        s.scan_finished();
        assert_eq!(
            s.message.as_deref(),
            Some("2 folders privacy blocked: open one to see why")
        );
        let mail = s
            .items()
            .into_iter()
            .find(|k| s.tree.name(k.0) == b"Mail")
            .unwrap()
            .0;
        s.selected = Some(mail);
        s.key(Action::Open);
        assert_eq!(s.folder, Tree::ROOT);
        assert_eq!(s.overlay, Some(Overlay::PrivacyBlocked));
        assert!(
            !s.key(Action::Quit),
            "a key closes the overlay without quitting"
        );
        assert!(s.overlay.is_none());
    }

    #[test]
    fn double_click_opens() {
        let mut s = state();
        let big = s.items()[0].0;
        let t0 = Instant::now();
        let target = Target::Map {
            top: big,
            deepest: big,
        };
        s.click(target, t0);
        assert_eq!(s.folder, Tree::ROOT);
        s.click(target, t0 + Duration::from_millis(500));
        assert_eq!(s.folder, Tree::ROOT, "too slow for a double click");
        s.click(target, t0 + Duration::from_millis(700));
        assert_eq!(s.folder, big);
    }

    #[test]
    fn styles_colors_and_depths() {
        let mut s = state();
        s.key(Action::SwitchColor);
        assert_eq!(s.color_by, ColorMode::Ext);
        s.key(Action::MoreDepth);
        assert!(s.message.is_some());
        s.key(Action::SwitchStyle);
        assert_eq!((s.style, s.color_by), (MapStyle::Boxes, ColorMode::Top));
        for _ in 0..10 {
            s.key(Action::MoreDepth);
        }
        assert_eq!(s.box_depth, 6);
        s.key(Action::SwitchColor);
        assert!(s.message.is_some());
        s.key(Action::Help);
        assert_eq!(s.overlay, Some(Overlay::Help));
        s.key(Action::Quit);
        assert!(
            s.overlay.is_none(),
            "a key closes the help without quitting"
        );
        assert!(s.key(Action::Quit));
    }

    /// `y` asks to copy the full path of the item the status line describes: the hovered one,
    /// else the selected one (D-074).
    #[test]
    fn copying_asks_for_the_full_path() {
        let mut s = state();
        s.key(Action::Copy);
        let want = PathBuf::from("/home").join("big");
        assert_eq!(s.copy_request.take().map(PathBuf::from), Some(want.clone()));
        s.copied(Route::System, want.display().to_string());
        assert!(s.copied.is_some());
        s.key(Action::Down);
        assert!(s.copied.is_none(), "the next key clears the notice");

        let big = s.items()[0].0;
        let inner = s.tree.children(big)[1];
        let b = s.tree.children(inner)[0];
        s.hover(Target::Map {
            top: big,
            deepest: b,
        });
        s.key(Action::Copy);
        let want = PathBuf::from("/home").join("big").join("inner").join("b");
        assert_eq!(s.copy_request.take().map(PathBuf::from), Some(want));
    }

    /// `o` asks to show the item the status line describes, by its full path, whatever its name
    /// holds (D-079).
    #[test]
    fn showing_asks_for_the_full_path() {
        let mut s = state();
        s.key(Action::Reveal);
        let want = PathBuf::from("/home").join("big");
        assert_eq!(s.reveal_request.take(), Some(want.clone()));
        s.revealed(Shown::FileManager, &want);
        assert!(s.revealed.is_some());
        s.key(Action::Down);
        assert!(s.revealed.is_none(), "the next key clears the notice");

        let big = s.items()[0].0;
        let inner = s.tree.children(big)[1];
        let b = s.tree.children(inner)[0];
        s.hover(Target::Map {
            top: big,
            deepest: b,
        });
        s.key(Action::Reveal);
        let want = PathBuf::from("/home").join("big").join("inner").join("b");
        assert_eq!(s.reveal_request.take(), Some(want));

        let tree = build("home", vec![file("two\nlines", 1)], SizeMode::Disk);
        s.tree = tree;
        s.hover = None;
        s.selected = None;
        s.settle();
        s.key(Action::Reveal);
        assert_eq!(
            s.reveal_request.take(),
            Some(PathBuf::from("/home").join("two\nlines"))
        );
    }

    /// After the pointer rested on the map, moving the selection by key makes the status line,
    /// `y`, and `o` describe the newly selected item, until the pointer moves again (D-080).
    #[test]
    fn keys_that_move_the_selection_end_the_hover() {
        let mut s = state();
        let big = s.items()[0].0;
        let inner = s.tree.children(big)[1];
        let b = s.tree.children(inner)[0];
        let hover = Target::Map {
            top: big,
            deepest: b,
        };
        for action in [
            Action::Down,
            Action::Up,
            Action::PageDown,
            Action::PageUp,
            Action::First,
            Action::Last,
        ] {
            s.hover(hover);
            assert_eq!(s.described(), Some(b));
            s.key(action);
            assert_eq!(s.hover, None, "{action:?}");
            assert_eq!(s.described(), s.selected, "{action:?}");
        }
        s.key(Action::First);
        s.hover(hover);
        s.key(Action::Down);
        s.key(Action::Reveal);
        let second = s.items()[1].0;
        assert_eq!(s.reveal_request.take(), Some(s.full_path(second)));
        // Keys that don't move the selection keep the hover.
        s.hover(hover);
        s.key(Action::Copy);
        assert_eq!(s.hover, Some(b));
    }

    #[test]
    fn nothing_to_show_says_so() {
        let mut s = state();
        s.tree = build("home", vec![], SizeMode::Disk);
        s.hover = None;
        s.selected = None;
        s.settle();
        s.key(Action::Reveal);
        assert_eq!(s.reveal_request, None);
        assert_eq!(s.message.as_deref(), Some("nothing to show"));
    }

    #[test]
    fn paths_that_are_not_plain_text_are_not_copied() {
        let tree = build("home", vec![file("two\nlines", 1)], SizeMode::Disk);
        let mut s = state();
        s.tree = tree;
        s.selected = None;
        s.settle();
        s.key(Action::Copy);
        assert_eq!(s.copy_request, None);
        assert_eq!(
            s.message.as_deref(),
            Some("can't copy: the path has control characters")
        );
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            s.root_path = PathBuf::from(std::ffi::OsStr::from_bytes(b"/ho\xFFme"));
            s.key(Action::Copy);
            assert_eq!(s.copy_request, None);
            assert_eq!(
                s.message.as_deref(),
                Some("can't copy: the path isn't valid text")
            );
        }
    }

    #[test]
    fn without_color_only_boxes() {
        let mut s = state();
        s.depth = Depth::None;
        s.style = MapStyle::Boxes;
        s.key(Action::SwitchStyle);
        assert_eq!(s.style, MapStyle::Boxes);
        assert!(s.message.is_some());
    }
}
