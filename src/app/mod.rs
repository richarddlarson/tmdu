//! The interactive explorer (spec 11 §4): an event loop that merges scan records, handles keys,
//! mouse, and resizes, and redraws only the rows that changed.

pub mod input;
pub mod state;
pub mod view;

use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;
use std::sync::mpsc::TryRecvError;
use std::time::{Duration, Instant};

use crossterm::event;

use crate::render::frame::{Depth, Frame};
use crate::scan::{self, ScanEvent, ScanOptions, StartError, display_path};
use crate::term::session::Session;
use input::Action;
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
    let mut state = State::new(tree, display_path(&scan.summary().root), settings);
    let session = Session::enter().map_err(AppError::Terminal)?;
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
                state.scanning = false;
                state.tree_changed();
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
            screen.draw(&composed.frame).map_err(AppError::Terminal)?;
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
                if handle(&mut state, &cache, &geometry, action) {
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

/// Applies one action. Returns true to quit.
fn handle(state: &mut State, cache: &MapCache, geometry: &Geometry, action: Action) -> bool {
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
        Action::RightClick if state.help => false,
        _ => state.key(action),
    }
}

/// The terminal as last drawn: each row's text, so only changed rows are written (spec 10 §9).
struct Terminal {
    depth: Depth,
    rows: Vec<String>,
    size: (usize, usize),
    /// The last frame's map was behind the scan.
    stale: bool,
}

impl Terminal {
    fn new(depth: Depth) -> Terminal {
        Terminal {
            depth,
            rows: Vec::new(),
            size: (0, 0),
            stale: false,
        }
    }

    /// Writes the rows that differ from the last frame, each positioned and cleared, inside
    /// synchronized-update markers so supporting terminals never show half a frame.
    fn draw(&mut self, frame: &Frame) -> io::Result<()> {
        let size = (frame.width(), frame.height());
        let mut out = String::from("\x1b[?2026h");
        if size != self.size {
            out.push_str("\x1b[2J");
            self.rows.clear();
            self.size = size;
        }
        self.rows.resize(frame.height(), String::from("\u{0}"));
        for y in 0..frame.height() {
            let row = frame.row_ansi(y, self.depth, true);
            if row != self.rows[y] {
                // Erase the line first: erasing after the text could clear a full row's last cell.
                let _ = write!(out, "\x1b[{};1H\x1b[2K", y + 1);
                out.push_str(&row);
                self.rows[y] = row;
            }
        }
        out.push_str("\x1b[?2026l");
        let mut stdout = io::stdout().lock();
        stdout.write_all(out.as_bytes())?;
        stdout.flush()
    }
}
