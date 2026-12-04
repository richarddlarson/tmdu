//! The scan engine (spec 05 §4). This version runs the backend on one worker thread; the parallel
//! work-stealing engine replaces its loop in R-006 without changing what it sends.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use super::ScanOptions;
use super::backend::{
    Backend, DirJob, FileId, Flags, Kind, MountClass, Record, RecordBuilder, RecordEntry,
};
use super::names;

/// What the worker sends to the tree owner.
#[derive(Debug)]
pub enum ScanEvent {
    /// One directory's listing. A directory's record always comes before its subdirectories'.
    Record(Record),
    /// The scan is over (complete, or cancelled).
    Finished,
}

/// Lists every directory below `root` depth-first and sends one record per directory.
pub fn run(
    backend: &dyn Backend,
    root: DirJob,
    options: &ScanOptions,
    cancel: &AtomicBool,
    events: &Sender<ScanEvent>,
) {
    let mut stack = vec![root];
    let mut next_id: u32 = 1;
    let mut linked: HashSet<FileId> = HashSet::new();
    let mut builder = RecordBuilder::default();

    while let Some(job) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        builder.clear();
        let error = backend.read_dir(&job, &mut builder).err();
        let mut record = Record {
            dir: job.id,
            error,
            names: builder.names.clone(),
            entries: Vec::with_capacity(builder.entries.len()),
            skipped: builder.skipped,
        };
        let first_child = stack.len();

        for &(name_start, name_len, meta) in &builder.entries {
            let name = &builder.names[name_start as usize..(name_start + name_len) as usize];
            let mut flags = meta.flags;
            let (mut disk, mut apparent) = (meta.disk, meta.apparent);

            // Hard links: count a file once, where the scan first meets it (spec 06 §3).
            if meta.kind != Kind::Dir
                && meta.links.is_some_and(|links| links > 1)
                && let Some(id) = meta.id
                && !linked.insert(id)
            {
                flags.insert(Flags::HARD_LINK);
                disk = 0;
                apparent = 0;
            }

            let mut child = None;
            if meta.kind == Kind::Dir {
                let path = job.path.join(names::to_os(name));
                let skip = if meta.mount == job.mount {
                    None
                } else {
                    skip_reason(backend.classify_mount(&path), *options)
                };
                if let Some(reason) = skip {
                    flags.insert(reason);
                } else {
                    let id = next_id;
                    next_id = next_id.saturating_add(1);
                    child = Some(id);
                    stack.push(DirJob {
                        id,
                        path,
                        depth: job.depth + 1,
                        mount: meta.mount,
                    });
                }
            }

            record.entries.push(RecordEntry {
                name_start,
                name_len,
                kind: meta.kind,
                flags,
                disk,
                apparent,
                child,
            });
        }

        // Pop subdirectories in listing order.
        stack[first_child..].reverse();
        if events.send(ScanEvent::Record(record)).is_err() {
            return; // Nobody is listening any more.
        }
    }
    let _ = events.send(ScanEvent::Finished);
}

/// Whether to skip a mount point, and the flag that says why (spec 06 §4).
fn skip_reason(class: MountClass, options: ScanOptions) -> Option<Flags> {
    match class {
        MountClass::NotMount => None,
        MountClass::Virtual => Some(Flags::VIRTUAL),
        MountClass::DuplicateView => Some(Flags::DUPLICATE_VIEW),
        MountClass::Image if !options.all_mounts => Some(Flags::IMAGE),
        MountClass::Network if !options.network => Some(Flags::NETWORK),
        _ if options.one_file_system => Some(Flags::OTHER_FILESYSTEM),
        _ => None,
    }
}
