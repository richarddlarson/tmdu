//! The scan engine (spec 05 §4): worker threads list directories through a backend, each keeping
//! a local depth-first queue and stealing from the others when it runs dry. Every directory's
//! record is sent before its subdirectories are queued, so the tree owner always merges a parent
//! before its children.

use std::collections::HashSet;
use std::hash::{BuildHasher, Hash};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use crossbeam_deque::{Injector, Stealer, Worker};
use rustc_hash::FxBuildHasher;

use super::ScanOptions;
use super::backend::{
    Backend, DirJob, FileId, Flags, Kind, MountClass, Record, RecordBuilder, RecordEntry,
};
use super::names;

/// What the workers send to the tree owner.
#[derive(Debug)]
pub enum ScanEvent {
    /// One directory's listing. A directory's record always comes before its subdirectories'.
    Record(Record),
    /// The scan is over (complete, or cancelled).
    Finished,
}

/// Emptied records the tree owner hands back for workers to fill again (R-028), so a directory's
/// buffers are reused rather than allocated by a worker and freed by the tree owner's thread,
/// which some allocators (musl's) handle slowly.
#[derive(Default)]
pub struct RecordPool {
    records: Injector<Record>,
}

/// The most records the pool holds; the rest are freed.
const POOL_SIZE: usize = 32;
/// Records with more room than this are freed rather than kept, to bound the memory held.
const POOL_NAMES: usize = 16 * 1024;
const POOL_ENTRIES: usize = 512;

impl RecordPool {
    /// An empty record, reused if one is available.
    fn take(&self) -> Record {
        std::iter::repeat_with(|| self.records.steal())
            .find(|steal| !steal.is_retry())
            .and_then(crossbeam_deque::Steal::success)
            .unwrap_or_default()
    }

    /// Hands back a merged record for reuse.
    pub fn give(&self, mut record: Record) {
        if self.records.len() < POOL_SIZE
            && record.names.capacity() <= POOL_NAMES
            && record.entries.capacity() <= POOL_ENTRIES
        {
            record.names.clear();
            record.entries.clear();
            self.records.push(record);
        }
    }
}

/// Shards of the hard-link set, to keep lock contention low (spec 05 §4).
const SHARDS: usize = 64;

/// The set of files with several hard links seen so far (spec 06 §3). On Windows every file is
/// here, as listings have no link count (spec 09 §4), so the usual case is kept small: an id that
/// fits in 64 bits on the first volume seen (every NTFS id and Unix inode on the scan's own
/// filesystem) is stored as those 8 bytes, exactly; anything else with its full identity (D-068).
struct Linked {
    short: Vec<Mutex<HashSet<u64, FxBuildHasher>>>,
    long: Vec<Mutex<HashSet<FileId, FxBuildHasher>>>,
    /// The volume whose ids go in `short`: the first one seen.
    home: OnceLock<u64>,
}

impl Linked {
    fn new() -> Linked {
        Linked {
            short: (0..SHARDS)
                .map(|_| Mutex::new(HashSet::with_hasher(FxBuildHasher)))
                .collect(),
            long: (0..SHARDS)
                .map(|_| Mutex::new(HashSet::with_hasher(FxBuildHasher)))
                .collect(),
            home: OnceLock::new(),
        }
    }

    /// True if this is the first sighting of the file.
    fn first(&self, id: FileId) -> bool {
        let home = *self.home.get_or_init(|| id.volume);
        if id.volume == home
            && let Ok(file) = u64::try_from(id.file)
        {
            return insert(&self.short, file);
        }
        insert(&self.long, id)
    }
}

/// Inserts `key` into its shard; true if it was not there. The shard comes from the hash's top
/// bits, so each shard's own table, which places keys by the low bits, still spreads them.
fn insert<K: Hash + Eq>(shards: &[Mutex<HashSet<K, FxBuildHasher>>], key: K) -> bool {
    let shard =
        usize::try_from(FxBuildHasher.hash_one(&key) >> (u64::BITS - SHARDS.ilog2())).unwrap_or(0);
    shards[shard]
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(key)
}

/// What the workers share.
struct Shared<'a> {
    backend: &'a dyn Backend,
    pool: &'a RecordPool,
    options: ScanOptions,
    cancel: &'a AtomicBool,
    events: Sender<ScanEvent>,
    injector: Injector<DirJob>,
    stealers: Vec<Stealer<DirJob>>,
    /// Jobs queued or being listed. The scan is over when it reaches zero.
    outstanding: AtomicUsize,
    next_id: AtomicU32,
    linked: Linked,
    /// Idle workers wait here for new jobs or the end of the scan.
    idle: Mutex<()>,
    wake: Condvar,
    sleepers: AtomicUsize,
}

/// Lists every directory below `root` with `threads` workers and sends one record per directory,
/// then `Finished`.
pub fn run(
    backend: &dyn Backend,
    root: DirJob,
    options: &ScanOptions,
    threads: usize,
    cancel: &AtomicBool,
    events: &Sender<ScanEvent>,
    pool: &RecordPool,
) {
    let threads = threads.max(1);
    let workers: Vec<Worker<DirJob>> = (0..threads).map(|_| Worker::new_lifo()).collect();
    let shared = Shared {
        backend,
        pool,
        options: *options,
        cancel,
        events: events.clone(),
        injector: Injector::new(),
        stealers: workers.iter().map(Worker::stealer).collect(),
        outstanding: AtomicUsize::new(1),
        next_id: AtomicU32::new(1),
        linked: Linked::new(),
        idle: Mutex::new(()),
        wake: Condvar::new(),
        sleepers: AtomicUsize::new(0),
    };
    shared.injector.push(root);
    thread::scope(|scope| {
        let mut started = 0;
        for (index, local) in workers.into_iter().enumerate() {
            let shared = &shared;
            let spawned = thread::Builder::new()
                .name(format!("tmdu-scan-{index}"))
                .spawn_scoped(scope, move || work(shared, &local));
            started += usize::from(spawned.is_ok());
        }
        if started == 0 {
            // Not even one thread could start: list on this one instead.
            work(&shared, &Worker::new_lifo());
        }
    });
    let _ = events.send(ScanEvent::Finished);
}

/// One worker: take a job (own queue, then the injector, then other workers), list it, repeat
/// until every job is done or the scan is cancelled.
fn work(shared: &Shared, local: &Worker<DirJob>) {
    // If this worker panics, its job never finishes: stop the others instead of leaving them
    // waiting. (Release builds abort on panic; this matters in tests and debug builds.)
    struct StopOnPanic<'a, 'b>(&'a Shared<'b>);
    impl Drop for StopOnPanic<'_, '_> {
        fn drop(&mut self) {
            if thread::panicking() {
                self.0.cancel.store(true, Ordering::Relaxed);
                self.0.wake.notify_all();
            }
        }
    }
    let _stop = StopOnPanic(shared);
    let mut builder = RecordBuilder::default();
    let mut children = Vec::new();
    loop {
        if shared.cancel.load(Ordering::Relaxed) {
            break;
        }
        let Some(job) = find_job(shared, local) else {
            if shared.outstanding.load(Ordering::Acquire) == 0 {
                break;
            }
            wait(shared);
            continue;
        };
        if !list(shared, local, &mut builder, &mut children, &job) {
            // Nobody is listening any more: stop everyone.
            shared.cancel.store(true, Ordering::Relaxed);
            break;
        }
        if shared.outstanding.fetch_sub(1, Ordering::AcqRel) == 1 {
            // That was the last job: wake everyone so they can exit.
            let _guard = shared.idle.lock();
            shared.wake.notify_all();
        }
    }
    let _guard = shared.idle.lock();
    shared.wake.notify_all();
}

fn find_job(shared: &Shared, local: &Worker<DirJob>) -> Option<DirJob> {
    local.pop().or_else(|| {
        std::iter::repeat_with(|| {
            shared
                .injector
                .steal_batch_and_pop(local)
                .or_else(|| shared.stealers.iter().map(Stealer::steal).collect())
        })
        .find(|steal| !steal.is_retry())
        .and_then(crossbeam_deque::Steal::success)
    })
}

/// Waits briefly for work. The timeout bounds the cost of a missed wake-up.
fn wait(shared: &Shared) {
    let guard = shared
        .idle
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    shared.sleepers.fetch_add(1, Ordering::AcqRel);
    let _ = shared
        .wake
        .wait_timeout(guard, Duration::from_millis(2))
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    shared.sleepers.fetch_sub(1, Ordering::AcqRel);
}

/// Lists one directory, sends its record, then queues its subdirectories. Returns false if the
/// tree owner has gone.
fn list(
    shared: &Shared,
    local: &Worker<DirJob>,
    builder: &mut RecordBuilder,
    children: &mut Vec<DirJob>,
    job: &DirJob,
) -> bool {
    builder.clear();
    let error = shared.backend.read_dir(job, builder).err();
    let mut record = shared.pool.take();
    record.dir = job.id;
    record.error = error;
    record.entries.reserve(builder.entries.len());
    record.skipped = builder.skipped;
    record.own = builder.own;

    for &(name_start, name_len, meta) in &builder.entries {
        let name = &builder.names[name_start as usize..(name_start + name_len) as usize];
        let mut flags = meta.flags;
        let (mut disk, mut apparent) = (meta.disk, meta.apparent);

        // Hard links: count a file once, where the scan first meets it (spec 06 §3).
        if meta.kind != Kind::Dir
            // Where the listing has no link count (Windows), every file with an identity is
            // checked (spec 09 §4).
            && meta.links.map_or(meta.id.is_some(), |links| links > 1)
            && let Some(id) = meta.id
            && !shared.linked.first(id)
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
                skip_reason(
                    shared.backend.classify_mount(&path, meta.mount),
                    shared.options,
                )
            };
            if let Some(reason) = skip {
                flags.insert(reason);
            } else {
                let id = shared.next_id.fetch_add(1, Ordering::Relaxed);
                child = Some(id);
                children.push(DirJob {
                    id,
                    path,
                    depth: job.depth + 1,
                    mount: meta.mount,
                    parent: builder.handle.clone(),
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

    // Only the subdirectory jobs hold the parent's handle from here on.
    builder.handle = None;
    // Copied into the reused record's buffer, which usually has room already; the builder keeps
    // its own, grown to the largest directory seen.
    record.names.extend_from_slice(&builder.names);

    // The record goes first, so the owner knows the parent before any child (spec 05 §4).
    if shared.events.send(ScanEvent::Record(record)).is_err() {
        return false;
    }
    if !children.is_empty() {
        shared
            .outstanding
            .fetch_add(children.len(), Ordering::AcqRel);
        // Last in, first out: push in reverse so subdirectories are listed in listing order.
        for child in children.drain(..).rev() {
            local.push(child);
        }
        if shared.sleepers.load(Ordering::Acquire) > 0 {
            shared.wake.notify_all();
        }
    }
    true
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

#[cfg(test)]
mod tests {
    use super::{FileId, Linked};

    fn id(volume: u64, file: u128) -> FileId {
        FileId { volume, file }
    }

    /// Each file counts once, whichever set holds it, and different files never collide: same
    /// low 64 bits on another volume, or ids wider than 64 bits (D-068).
    #[test]
    fn each_file_is_first_once() {
        let linked = Linked::new();
        assert!(linked.first(id(7, 42)));
        assert!(!linked.first(id(7, 42)));
        assert!(linked.first(id(7, 43)));
        // Another volume, same file number: another file.
        assert!(linked.first(id(8, 42)));
        assert!(!linked.first(id(8, 42)));
        // A 128-bit id (ReFS) whose low half matches an id already seen: another file.
        let wide = (1u128 << 64) + 42;
        assert!(linked.first(id(7, wide)));
        assert!(!linked.first(id(7, wide)));
        assert!(!linked.first(id(7, 42)));
        // Many files spread over the shards, each first once.
        for file in 1_000..5_000 {
            assert!(linked.first(id(7, file)));
        }
        for file in 1_000..5_000 {
            assert!(!linked.first(id(7, file)));
        }
    }
}
