//! The interactive explorer (spec 11 §4): an event loop that merges scan records, handles keys,
//! mouse, and resizes, and redraws only the cells that changed.

pub mod input;
pub mod reveal;
pub mod state;
pub mod view;

use std::io::{self, Write};
use std::path::Path;
use std::sync::mpsc::TryRecvError;
use std::time::{Duration, Instant};

use crossterm::event;

use crate::render::frame::{Depth, Frame};
use crate::scan::{self, ScanEvent, ScanOptions, StartError};
use crate::term::clipboard::Clipboard;
use crate::term::session::Session;
use input::Action;
use reveal::Revealer;
use state::{Settings, State};
use view::{Geometry, MapCache};

/// Why the explorer stopped with an error.
#[derive(Debug)]
pub enum AppError {
    /// The starting folder can't be scanned (exit code 2).
    Start(StartError),
    /// The terminal can't be read or written.
    Terminal(io::Error),
}

/// Redraws caused by the scan alone come at most this often (20 a second, D-021).
const FRAME: Duration = Duration::from_millis(50);
/// Time spent merging records per loop turn, so keys stay responsive on huge scans.
const MERGE_BUDGET: Duration = Duration::from_millis(25);

/// Runs the explorer on `root` until the user quits.
pub fn run(root: &Path, options: ScanOptions, settings: Settings) -> Result<(), AppError> {
    let (tree, scan) = scan::start(root, &options).map_err(AppError::Start)?;
    let started = Instant::now();
    let mut state = State::new(tree, scan.summary().root.clone(), settings);
    let session = Session::enter().map_err(AppError::Terminal)?;
    // Kept until the explorer ends: under X11 the copied text is served from it, and dropping it
    // hands the text to the clipboard manager (D-075).
    let mut clipboard = Clipboard::open();
    let revealer = Revealer::open();
    let mut screen = Terminal::new(settings.depth);
    let mut cache = MapCache::default();
    let mut geometry = Geometry::default();
    let mut scan = Some(scan);
    let mut dirty = true;
    let mut last_draw: Option<Instant> = None;

    loop {
        // Merge what the scan has sent, for a bounded time.
        if let Some(running) = &scan {
            let budget = Instant::now() + MERGE_BUDGET;
            let mut merged = false;
            let mut finished = false;
            loop {
                match running.events().try_recv() {
                    Ok(ScanEvent::Record(record)) => {
                        state.tree.merge(&record);
                        running.recycle(record);
                        merged = true;
                        if Instant::now() >= budget {
                            break;
                        }
                    }
                    Ok(ScanEvent::Finished) | Err(TryRecvError::Disconnected) => {
                        finished = true;
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
            if merged {
                state.tree_changed();
            }
            state.elapsed = started.elapsed();
            if finished {
                state.scan_finished();
                scan = None;
                dirty = true;
            }
        }

        // Draw: at once after input, at most 20 times a second while only the scan changes it.
        let now = Instant::now();
        let scanning = scan.is_some();
        let due = last_draw.is_none_or(|at| now.duration_since(at) >= FRAME);
        if dirty || (scanning && due) || (screen.stale && due) {
            let (w, h) = crate::term::caps::terminal_size()
                .map_or((80, 24), |(w, h)| (usize::from(w), usize::from(h)));
            let composed = view::compose(&state, &mut cache, w, h, now);
            geometry = composed.geometry;
            state.list_top = geometry.list_first;
            state.page = geometry.list.map_or(1, |l| l.1.max(1));
            screen.stale = composed.stale;
            screen.draw(composed.frame).map_err(AppError::Terminal)?;
            last_draw = Some(now);
            dirty = false;
        }

        // Wait for input: briefly while the scan runs or a redraw is pending, otherwise until
        // something happens.
        let wait = if scanning || screen.stale {
            let since = last_draw.map_or(FRAME, |at| now.duration_since(at));
            Some(FRAME.saturating_sub(since).max(Duration::from_millis(5)))
        } else {
            None
        };
        let ready = match wait {
            Some(timeout) => event::poll(timeout).map_err(AppError::Terminal)?,
            None => true,
        };
        if !ready {
            continue;
        }
        // Handle this event and any others already queued before drawing again.
        loop {
            let event = event::read().map_err(AppError::Terminal)?;
            if let Some(action) = input::action(&event) {
                let mut tools = Tools {
                    clipboard: &mut clipboard,
                    revealer: &revealer,
                };
                if handle(&mut state, &mut tools, &cache, &geometry, action) {
                    drop(session);
                    return Ok(());
                }
                dirty = true;
            }
            if !event::poll(Duration::ZERO).map_err(AppError::Terminal)? {
                break;
            }
        }
    }
}

/// What the explorer reaches outside the terminal with, for the keys that use it.
struct Tools<'a> {
    clipboard: &'a mut Clipboard,
    revealer: &'a Revealer,
}

/// Applies one action. Returns true to quit.
fn handle(
    state: &mut State,
    tools: &mut Tools<'_>,
    cache: &MapCache,
    geometry: &Geometry,
    action: Action,
) -> bool {
    match action {
        Action::Hover { col, row } => {
            let target = view::target(state, cache, geometry, col.into(), row.into());
            state.hover(target);
            false
        }
        Action::Click { col, row } => {
            let target = view::target(state, cache, geometry, col.into(), row.into());
            state.click(target, Instant::now());
            false
        }
        Action::Resize => false,
        Action::RightClick if state.overlay.is_some() => false,
        _ => {
            let quit = state.key(action);
            // The copy happens here, where the terminal is owned: OSC 52 is written to it.
            if let Some(path) = state.copy_request.take() {
                let route = tools.clipboard.copy(&path);
                state.copied(route, path);
            }
            if let Some(path) = state.reveal_request.take() {
                match tools.revealer.show(&path) {
                    Ok(how) => state.revealed(how, &path),
                    Err(why) => state.message = Some(why.into()),
                }
            }
            quit
        }
    }
}

/// The terminal as last drawn, so only the cells that changed are written (spec 10 §9, D-072).
struct Terminal {
    depth: Depth,
    shown: Option<Frame>,
    /// The last frame's map was behind the scan.
    stale: bool,
}

impl Terminal {
    fn new(depth: Depth) -> Terminal {
        Terminal {
            depth,
            shown: None,
            stale: false,
        }
    }

    /// Writes what differs from the last frame, in one write, inside synchronized-update markers
    /// so supporting terminals never show half a frame. A new size starts from a cleared screen.
    fn draw(&mut self, frame: Frame) -> io::Result<()> {
        let mut out = String::from("\x1b[?2026h");
        let same_size = self
            .shown
            .as_ref()
            .is_some_and(|f| (f.width(), f.height()) == (frame.width(), frame.height()));
        if !same_size {
            out.push_str("\x1b[2J");
            self.shown = None;
        }
        frame.update_ansi(self.shown.as_ref(), self.depth, true, &mut out);
        out.push_str("\x1b[?2026l");
        self.shown = Some(frame);
        let mut stdout = io::stdout().lock();
        stdout.write_all(out.as_bytes())?;
        stdout.flush()
    }
}
