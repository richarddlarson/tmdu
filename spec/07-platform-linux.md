# 07 — Linux: Fast Path and Filesystems

How the Linux backend (`scan/linux.rs`) produces the result defined in spec 06 as fast as the kernel
allows. Built in R-006; where the code differs from this page, D-052 says how and why. Every
technique marked **[measure]** is kept only if the benchmarks in spec 13 show a gain (D-024); the
others are baseline.

## 1. Baseline system calls
- **Open directories** with `openat(AT_FDCWD, path, O_RDONLY | O_DIRECTORY | O_NOFOLLOW |
  O_CLOEXEC)`. `O_NOFOLLOW` and `O_DIRECTORY` make a directory replaced by a symlink between listing
  and opening fail safely instead of being followed (spec 17 §2).
- **List** with `getdents64` into a large reusable per-thread buffer (128 KiB) instead of
  `readdir`'s small default, cutting system calls on big directories. Each entry's `d_type` tells
  directories from files without a stat when the filesystem fills it in; `DT_UNKNOWN` falls back to
  the stat below.
- **Per-entry metadata** with `statx(dirfd, name, AT_SYMLINK_NOFOLLOW | AT_STATX_DONT_SYNC,
  mask)`, relative to the open directory, so the kernel never re-walks the path. The mask asks only
  for `STATX_TYPE | STATX_MODE | STATX_NLINK | STATX_INO | STATX_SIZE | STATX_BLOCKS`, and
  `STATX_MNT_ID` for subdirectories. `AT_STATX_DONT_SYNC` stops network filesystems from making a
  server round-trip just to refresh attributes.
- **A directory's own metadata** comes from `fstat` on the handle that is already open, never from
  a second path lookup.
- **Fallback:** kernels older than 4.11 (no `statx`) use `fstatat` with the same flags (minus
  `DONT_SYNC`) and the device number instead of the mount id. The check is made once at startup.

## 2. Mount classification
- At startup, read `/proc/self/mountinfo` once into a table keyed by mount id: mount point,
  filesystem type, and source. A subdirectory whose `stx_mnt_id` differs from its parent's is a mount
  point; its class (spec 06 §4) comes from the filesystem type in the table, with no extra system
  call per directory.
- **Virtual:** `proc`, `sysfs`, `devtmpfs`, `devpts`, `cgroup`, `cgroup2`, `debugfs`, `tracefs`,
  `securityfs`, `pstore`, `bpf`, `configfs`, `fusectl`, `mqueue`, `hugetlbfs`, `autofs`,
  `binfmt_misc`, `efivarfs`, `rpc_pipefs`, `nsfs`.
- **Image-backed:** `squashfs` (snaps under `/snap`, mounted AppImages), `overlay` (Docker and
  Podman container roots), `fuse.squashfuse`.
- **Network:** `nfs`, `nfs4`, `cifs`, `smb3`, `9p` (when not a local VM share), `ceph`,
  `glusterfs`, `fuse.sshfs`, `fuse.rclone`, `davfs`, `afs`.
- Anything else is normal. `tmpfs` is normal: its files really use memory and swap.
- **The portable backend** (D-044) has no mount ids: it looks at a directory only when its device
  number changes, and looks its path up in the same table; a new device that is not a mount point
  there (a btrfs subvolume) is part of its parent's mount.

- **Long paths:** a path the kernel rejects as too long (`ENAMETOOLONG`) is opened a piece of
  under 3,800 bytes at a time, each relative to the last (D-052).

## 3. Concurrency
- Default threads: logical CPUs, capped at 32 (spec 05 §4).
- **Network filesystems** (when entered with `--network`, or as the starting filesystem) are
  latency-bound, not CPU-bound: jobs on them may use up to 4× the CPU count of threads, up to 64,
  **[measure]**.
- `RLIMIT_NOFILE` is left alone: a worker holds one directory open at a time (D-052).

## 4. Spinning disks
- Detect rotational devices from `/sys/dev/block/<major>:<minor>/queue/rotational` (following the
  device of the starting filesystem to its whole disk).
- On a rotational disk, directories with more than 1,000 entries are `statx`-ed **in inode-number
  order** instead of name order, which turns random seeks into mostly sequential reads on ext4 and
  XFS **[measure]**.
- Fewer threads help a single spinning disk: default to 2× CPU count capped at 8 there
  **[measure]**.

## 5. Filesystem notes
| Filesystem | Notes |
|------------|-------|
| **ext4** | `d_type` always filled. Directory order is hash order, so the inode sort (§4) matters on HDDs. |
| **XFS** | `d_type` filled on any XFS formatted in the last decade (`ftype=1`); old volumes return `DT_UNKNOWN`. Reflinked files share blocks (spec 06 §3). |
| **btrfs** | Subvolumes have their own device numbers but the same mount id, so `-x` uses mount ids (spec 06 §4). `st_blocks` reports allocation before transparent compression, and shared extents (snapshots, reflinks) are counted per file, as `du` does; exact accounting is R-022. |
| **ZFS** | `st_blocks` reflects compression, so disk usage can be far below apparent size; that is correct. Datasets are separate mounts. |
| **F2FS, NTFS (ntfs3), exFAT, FAT** | Standard behavior through the same calls. |
| **NFS, SMB** | Skipped unless `--network` (spec 06 §4). `AT_STATX_DONT_SYNC` avoids per-file server round-trips. |
| **FUSE** | Classified by its subtype (`fuse.sshfs` is network; local FUSE is normal). |

## 6. Later options
- **`io_uring` batched `statx`** (kernel 5.6+): submit the metadata requests of a whole directory at
  once instead of one system call each. It can help when system-call overhead dominates; it is
  often disabled in containers and hardened kernels, so it must fall back cleanly. R-014,
  **[measure]**.
- Nothing like the NTFS master file table exists generally on Linux; `getdents64` plus `statx` is the
  practical floor.

## 7. Build
- Targets `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, fully static (D-007). musl's
  allocator is slow under many threads, so `mimalloc` is the most likely gain here (D-023,
  **[measure]**).
- No glibc-only features are used, so the static binary runs on any distribution.
