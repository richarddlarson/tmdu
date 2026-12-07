//! Directory handles kept open for subdirectories, so they can be opened relative to their
//! parent (D-053 on Linux and macOS, D-067 on Windows): which listed directories keep their
//! handle, and the limit on how many are kept at once. Generic over the handle type, so every
//! platform shares this bookkeeping and its tests.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::backend::{DirHandle, RecordBuilder};

/// The most directory handles kept open for subdirectories at once (D-053). Beyond it, a
/// subdirectory is opened by its full path.
pub const MAX_KEPT: usize = 256;

/// A directory handle kept open for its subdirectories, counted against the keeper's limit.
pub struct Kept<T> {
    pub handle: T,
    count: Arc<AtomicUsize>,
}

impl<T> Drop for Kept<T> {
    fn drop(&mut self) {
        self.count.fetch_sub(1, Ordering::Relaxed);
    }
}

/// A listed directory's handle: kept for its subdirectories, or only this worker's.
pub enum Opened<T> {
    Kept(Arc<Kept<T>>),
    Own(T),
}

impl<T> Opened<T> {
    pub fn handle(&self) -> &T {
        match self {
            Opened::Kept(kept) => &kept.handle,
            Opened::Own(handle) => handle,
        }
    }
}

/// Decides which listed directories keep their handle for their subdirectories.
pub struct Keeper {
    /// Handles kept right now.
    pub count: Arc<AtomicUsize>,
    limit: usize,
}

impl Keeper {
    pub fn new(limit: usize) -> Keeper {
        Keeper {
            count: Arc::new(AtomicUsize::new(0)),
            limit,
        }
    }

    /// Keeps `handle` for the subdirectories of the directory `out` is listing, unless too many
    /// are kept already.
    pub fn keep<T: Send + Sync + 'static>(&self, handle: T, out: &mut RecordBuilder) -> Opened<T> {
        if self.count.fetch_add(1, Ordering::Relaxed) < self.limit {
            let kept = Arc::new(Kept {
                handle,
                count: Arc::clone(&self.count),
            });
            out.keep_for_children(Arc::clone(&kept) as DirHandle);
            Opened::Kept(kept)
        } else {
            self.count.fetch_sub(1, Ordering::Relaxed);
            Opened::Own(handle)
        }
    }
}

/// The parent's kept handle in a subdirectory's job, if it kept one of type `T`.
pub fn parent<T: 'static>(parent: Option<&DirHandle>) -> Option<&Kept<T>> {
    parent.and_then(|handle| handle.as_ref().downcast_ref::<Kept<T>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Handles are kept until the limit, released when the last holder is done, and found again
    /// by type in a subdirectory's job.
    #[test]
    fn handles_are_kept_up_to_the_limit() {
        let keeper = Keeper::new(2);
        let mut first = RecordBuilder::default();
        let a = keeper.keep(1u32, &mut first);
        let mut second = RecordBuilder::default();
        let b = keeper.keep(2u32, &mut second);
        let mut third = RecordBuilder::default();
        let c = keeper.keep(3u32, &mut third);
        assert!(matches!(a, Opened::Kept(_)));
        assert!(matches!(b, Opened::Kept(_)));
        assert!(matches!(c, Opened::Own(3)));
        assert!(third.handle.is_none());
        assert_eq!(keeper.count.load(Ordering::Relaxed), 2);
        assert_eq!((*a.handle(), *b.handle(), *c.handle()), (1, 2, 3));

        let handle = first.handle.take().expect("the first handle is kept");
        assert_eq!(parent::<u32>(Some(&handle)).map(|k| k.handle), Some(1));
        assert!(parent::<u64>(Some(&handle)).is_none());
        assert!(parent::<u32>(None).is_none());

        // Released only when both the worker's copy and the job's copy are gone.
        drop(a);
        assert_eq!(keeper.count.load(Ordering::Relaxed), 2);
        drop(handle);
        assert_eq!(keeper.count.load(Ordering::Relaxed), 1);
        drop((b, second));
        assert_eq!(keeper.count.load(Ordering::Relaxed), 0);
    }
}
