//! The scanner (spec 06 to 09): `start` checks the starting folder, then lists it on a worker
//! thread; the caller owns the `Tree` and merges the records as they arrive.

pub mod attrbuf;
pub mod backend;
pub mod dirinfo;
pub mod engine;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod keep;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod mounts;
pub mod names;
pub mod portable;
pub mod synthetic;
pub mod tree;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;
#[cfg(windows)]
pub mod windows;

use std::fmt;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use backend::{Backend, DirJob};
use engine::RecordPool;
pub use engine::ScanEvent;
use tree::{SizeMode, Tree};

/// What to scan and how (spec 11 §1, Scanning).
#[derive(Debug, Clone, Copy)]
pub struct ScanOptions {
    /// `-x`: stay on the starting filesystem.
    pub one_file_system: bool,
    /// `--network`: also scan network filesystems met below the start.
    pub network: bool,
    /// `--all-mounts`: also scan image-backed mounts.
    pub all_mounts: bool,
    /// Which size orders the tree.
    pub size_mode: SizeMode,
    /// `--backend`.
    pub backend: BackendKind,
    /// `-j`: worker threads for a fast backend (spec 05 §4). The portable backend always uses one.
    pub threads: Option<NonZeroUsize>,
}

/// Which backend lists directories (`--backend`, spec 06 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    /// The fast backend of this platform, or the portable one where none exists yet.
    Auto,
    /// The portable backend: standard library only, one thread; the correctness oracle.
    Portable,
}

/// The most worker threads used by default (spec 05 §4).
const MAX_DEFAULT_THREADS: usize = 32;

/// The backend `--backend auto` picks on this platform, as `--version` names it.
pub const AUTO_BACKEND: &str = if cfg!(target_os = "linux") {
    "linux"
} else if cfg!(target_os = "macos") {
    "macos"
} else if cfg!(windows) {
    "windows"
} else {
    "portable"
};

/// Makes the backend and the number of workers it runs with.
fn backend(options: &ScanOptions) -> (Box<dyn Backend>, usize) {
    let threads = options.threads.map_or_else(
        || {
            thread::available_parallelism()
                .map_or(1, NonZeroUsize::get)
                .min(MAX_DEFAULT_THREADS)
        },
        NonZeroUsize::get,
    );
    // The fast backend of this platform, if it has one yet.
    #[cfg(target_os = "linux")]
    let fast: Option<Box<dyn Backend>> = (options.backend == BackendKind::Auto)
        .then(|| Box::new(linux::Linux::new(threads)) as Box<dyn Backend>);
    #[cfg(windows)]
    let fast: Option<Box<dyn Backend>> = (options.backend == BackendKind::Auto)
        .then(|| Box::new(windows::Windows::new()) as Box<dyn Backend>);
    #[cfg(target_os = "macos")]
    let fast: Option<Box<dyn Backend>> = (options.backend == BackendKind::Auto)
        .then(|| Box::new(macos::MacOs::new()) as Box<dyn Backend>);
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    let fast: Option<Box<dyn Backend>> = None;
    match fast {
        Some(fast) => (fast, threads),
        // The oracle stays single-threaded, so it is obviously right (spec 06 §7).
        None => (Box::new(portable::Portable::new()), 1),
    }
}

impl Default for ScanOptions {
    fn default() -> Self {
        ScanOptions {
            one_file_system: false,
            network: false,
            all_mounts: false,
            size_mode: SizeMode::Disk,
            backend: BackendKind::Auto,
            threads: None,
        }
    }
}

/// Why a scan could not start: the starting path is missing, unreadable, or not a folder (exit
/// code 2, spec 11 §7).
#[derive(Debug)]
pub enum StartError {
    Unreadable(PathBuf, io::Error),
    NotADirectory(PathBuf),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartError::Unreadable(path, err) => {
                let reason = match err.kind() {
                    io::ErrorKind::NotFound => "no such folder".to_owned(),
                    io::ErrorKind::PermissionDenied => "permission denied".to_owned(),
                    _ => err.to_string(),
                };
                write!(f, "can't read {}: {reason}", display_path(path))
            }
            StartError::NotADirectory(path) => {
                write!(f, "{} is not a folder", display_path(path))
            }
        }
    }
}

impl std::error::Error for StartError {}

/// A path as text for messages, made safe for the terminal (spec 10 §8).
pub fn display_path(path: &Path) -> String {
    crate::render::text::sanitize_name(&names::to_stored(path.as_os_str()))
}

/// A running scan. Dropping it cancels the scan.
pub struct Scan {
    events: Receiver<ScanEvent>,
    cancel: Arc<AtomicBool>,
    pool: Arc<RecordPool>,
    started: SystemTime,
    clock: Instant,
    backend: &'static str,
    threads: usize,
    root: PathBuf,
}

/// What a finished scan reports besides the tree (spec 06 §6).
#[derive(Debug, Clone)]
pub struct Summary {
    /// The starting folder as an absolute path, links not resolved.
    pub root: PathBuf,
    pub started: SystemTime,
    pub elapsed: Duration,
    pub backend: &'static str,
    pub threads: usize,
}

/// Checks the starting folder and starts scanning it. Returns the tree, holding only the root
/// until records are merged, and the running scan.
pub fn start(path: &Path, options: &ScanOptions) -> Result<(Tree, Scan), StartError> {
    let unreadable = |err| StartError::Unreadable(path.to_path_buf(), err);
    // The starting path may be a link to a folder: that one link is followed (spec 06 §1).
    let metadata = fs::metadata(path).map_err(unreadable)?;
    if !metadata.is_dir() {
        return Err(StartError::NotADirectory(path.to_path_buf()));
    }
    let resolved = fs::canonicalize(path).map_err(unreadable)?;
    fs::read_dir(&resolved).map_err(unreadable)?;
    let (backend, threads) = backend(options);
    let root_meta = backend.root_meta(&resolved).map_err(unreadable)?;

    let root = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let root_name = root
        .file_name()
        .map_or_else(|| names::to_stored(root.as_os_str()), names::to_stored);
    let tree = Tree::new(
        &root_name,
        root_meta.disk,
        root_meta.apparent,
        options.size_mode,
    );

    let backend_name = backend.name();
    let cancel = Arc::new(AtomicBool::new(false));
    let (sender, events) = mpsc::channel();
    let job = DirJob {
        id: 0,
        path: resolved,
        depth: 0,
        mount: root_meta.mount,
        parent: None,
    };
    let pool = Arc::new(RecordPool::default());
    let worker_pool = Arc::clone(&pool);
    let worker_cancel = Arc::clone(&cancel);
    let worker_options = *options;
    thread::Builder::new()
        .name("tmdu-scan".to_owned())
        .spawn(move || {
            engine::run(
                &*backend,
                job,
                &worker_options,
                threads,
                &worker_cancel,
                &sender,
                &worker_pool,
            );
        })
        .map_err(unreadable)?;

    let scan = Scan {
        events,
        cancel,
        pool,
        started: SystemTime::now(),
        clock: Instant::now(),
        backend: backend_name,
        threads,
        root,
    };
    Ok((tree, scan))
}

impl Scan {
    /// The records as they arrive, for a caller that merges between frames.
    pub fn events(&self) -> &Receiver<ScanEvent> {
        &self.events
    }

    /// Hands a merged record back, so the scan reuses its buffers (R-028).
    pub fn recycle(&self, record: backend::Record) {
        self.pool.give(record);
    }

    /// Asks the scan to stop soon (checked before each directory).
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Waits for the scan to finish, merging every record into `tree`.
    pub fn finish(self, tree: &mut Tree) -> Summary {
        while let Ok(event) = self.events.recv() {
            match event {
                ScanEvent::Record(record) => {
                    tree.merge(&record);
                    self.recycle(record);
                }
                ScanEvent::Finished => break,
            }
        }
        self.summary()
    }

    /// The summary as of now.
    pub fn summary(&self) -> Summary {
        Summary {
            root: self.root.clone(),
            started: self.started,
            elapsed: self.clock.elapsed(),
            backend: self.backend,
            threads: self.threads,
        }
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Scans `path` to completion. A convenience for print mode, JSON mode, and tests.
pub fn scan(path: &Path, options: &ScanOptions) -> Result<(Tree, Summary), StartError> {
    let (mut tree, scan) = start(path, options)?;
    let summary = scan.finish(&mut tree);
    Ok((tree, summary))
}

/// The benchmark floor (spec 13 §3): lists everything below `path` with the same backend and
/// threads as a real scan, but only counts the entries instead of building a tree. Returns the
/// number of entries, the root included.
pub fn count(path: &Path, options: &ScanOptions) -> Result<(u64, Summary), StartError> {
    let (_, scan) = start(path, options)?;
    let mut entries = 1;
    while let Ok(event) = scan.events.recv() {
        match event {
            ScanEvent::Record(record) => {
                entries += record.entries.len() as u64;
                scan.recycle(record);
            }
            ScanEvent::Finished => break,
        }
    }
    Ok((entries, scan.summary()))
}
