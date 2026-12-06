# 06 — The Scanner: What a Scan Means

This document defines the result of a scan, identically for every platform. The platform documents
(07 Linux, 08 macOS, 09 Windows) say how each fast backend produces it, and spec 18 how that is
checked. Decisions: D-009, D-010, D-012, D-014, D-015.

## 1. What is scanned
- The **starting path** (default `.`) must be a directory. If it is a symbolic link to a directory,
  that one link is followed; nothing below it is.
- Every entry the OS lists in each directory is recorded, except `.` and `..`, including hidden
  files and system files.
- **Kinds:** directory, file (regular file), symlink (any link or reparse point that tmdu does not
  follow), other (devices, FIFOs, sockets, and anything else). "Files" in counts means every
  non-directory entry.
- Directories are never entered through links (D-014), and entries are never opened to read their
  data. On Windows, the portable backend opens files for **attributes only** (spec 09 §6); the fast
  backends open nothing but directories.

## 2. Sizes
Every entry has two sizes, both recorded during the scan so the explorer can switch between them
(spec 05 §3):

| Size | Meaning | Linux | macOS | Windows |
|------|---------|-------|-------|---------|
| **Disk usage** (default) | Space allocated on disk | `st_blocks × 512` | allocated size of all forks (`ATTR_FILE_ALLOCSIZE`) | `AllocationSize` from the directory listing |
| **Apparent** (`--apparent`) | Length of the file's data | `st_size` | total logical size of all forks (`ATTR_FILE_TOTALSIZE`) | `EndOfFile` from the directory listing |

- A **directory's own size** (the space its entry list takes) is included in its total, as `du` does.
- A **symlink's size** is the link's own size, never its target's.
- **Sparse and compressed files:** disk usage is whatever the filesystem reports as allocated, so it
  reflects sparseness and compression wherever the filesystem reports them (spec 07 §5 notes btrfs).
- A folder's size is the sum of everything below it, plus its own size. Sizes add with saturation,
  so a lying filesystem can't overflow a total.

## 3. Hard links and shared blocks (D-015)
- A file with more than one hard link is counted **once**, at the first place the scan meets it.
  Later sightings appear in the tree as entries of size 0 flagged `hard link`, so the tree still
  shows every name. Because the scan is parallel, which name gets the size can vary between runs;
  the totals of the scan root never do.
- File identity: (device, inode) on Linux and macOS; (volume serial number, file id) on Windows.
- Blocks shared between different files (APFS clones, btrfs and XFS reflinks, ReFS block cloning,
  snapshots, deduplicated volumes) are counted for each file. tmdu can therefore show more than the
  disk's used space on such filesystems; the help text and the README say so.

## 4. Mounts and special filesystems (D-014)
When the scan meets a directory that is the root of another mounted filesystem (a mount point), it
classifies the filesystem:

| Class | Examples | Default | Option |
|-------|----------|---------|--------|
| **Normal** | ext4, XFS, btrfs, ZFS, APFS, HFS+, NTFS, ReFS, FAT, exFAT, tmpfs | entered | `-x` stops at it |
| **Virtual** | procfs, sysfs, devtmpfs, devpts, cgroup/cgroup2, debugfs, tracefs, securityfs, pstore, bpf, configfs, fusectl, mqueue, hugetlbfs, autofs, binfmt_misc, devfs (macOS) | skipped | none |
| **Image-backed** | squashfs (snaps, AppImages), overlay (container roots) | skipped | `--all-mounts` |
| **Network** | NFS, SMB/CIFS, SSHFS and other FUSE network mounts, AFP, WebDAV | skipped | `--network` |

- A skipped mount point appears in the tree as an empty directory flagged with the reason
  (`virtual`, `image`, `network`, `other filesystem`), so the user can see what was left out.
- **One filesystem (`-x`)** means one *mount*: Linux compares mount ids (`statx` `STATX_MNT_ID`,
  falling back to the device number), so btrfs subvolumes on the same mount are not boundaries;
  macOS treats the volumes of one APFS volume group as one (spec 08 §4). On Windows, volume mount
  points are reparse points and are never entered (spec 09 §2), so a scan always stays on one volume
  and `-x` changes nothing.
- The starting path's own filesystem is scanned whatever its class (scanning an NFS share directly
  works without `--network`).

## 5. Errors
- A directory that cannot be listed is recorded with the flag `unreadable` and a reason: permission
  denied, privacy protection (macOS; shown as `privacy blocked`, D-060), vanished (deleted while
  scanning), or other. Its size is its own entry's size.
- An entry whose metadata cannot be read is skipped and counted in the scan's error total.
- Entries that vanish between listing and reading their metadata are ignored silently: they no longer
  exist, so they use no space.
- No error stops the scan, except a starting path that can't be read: that is a fatal error with exit
  code 2 (spec 11 §7).

## 6. Progress and summary
- While scanning, the engine reports, at most 20 times a second: entries found, bytes found (in the
  active size mode), directories listed and pending, errors, elapsed time, and one recently listed
  path.
- At the end: total entries, files, directories, errors, skipped mounts (by class), threads used,
  backend used, and elapsed time. Print mode shows this in its header line (spec 11 §3).

## 7. The oracle (D-012)
- The **portable backend** uses only `std::fs::read_dir` and `symlink_metadata`, plus, where `std`
  can't provide a field, the plainest per-file OS call: on Unix, `MetadataExt` gives blocks, inode,
  device, and link count; on Windows, each file is opened for attributes only and queried with
  `GetFileInformationByHandleEx` (`FileStandardInfo`, `FileIdInfo`). It runs single-threaded through
  the same engine interface. It is slow on purpose: its job is to be obviously right.
- **Equivalence:** for the same folder, unchanged during both scans, the fast backend and the oracle
  must produce identical trees: the same names, kinds, both sizes, counts, flags, and totals, after
  sorting (spec 18 §4). Only the choice of which hard-link name carries the size may differ.
