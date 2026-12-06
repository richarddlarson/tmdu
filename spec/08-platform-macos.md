# 08 — macOS: Fast Path and Filesystems

How the macOS backend (`scan/macos.rs`) produces the result defined in spec 06. Built in R-007;
where the code differs from this page, D-057 says how and why. Techniques marked **[measure]** are
kept only if benchmarks show a gain (D-024).

## 1. Bulk attributes: one call per batch of entries
- macOS's fastest way to list a directory is **`getattrlistbulk(2)`** (macOS 10.10 and later): one
  call returns the names **and** the requested attributes of many entries, so there is no per-file
  `lstat` at all. The Linux backend needs one `statx` per entry; this one needs about one system call
  per few hundred entries.
- Open the directory with `openat(parent, name, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)`
  relative to the parent's kept handle, as on Linux (D-053; the code is shared, `scan/unix.rs`),
  then call `getattrlistbulk(fd, &attrlist, buf, 256 KiB, 0)` until it returns 0. A path longer
  than macOS's `PATH_MAX` (1,024 bytes) is opened in pieces of under 900 bytes.
- Attributes requested:
  - common: `ATTR_CMN_RETURNED_ATTRS`, `ATTR_CMN_NAME`, `ATTR_CMN_ERROR`, `ATTR_CMN_OBJTYPE`,
    `ATTR_CMN_FILEID`, `ATTR_CMN_FLAGS`;
  - files: `ATTR_FILE_LINKCOUNT`, `ATTR_FILE_TOTALSIZE` (apparent, all forks),
    `ATTR_FILE_ALLOCSIZE` (disk usage, all forks);
  - no directory attributes (below).
- Parse the packed buffer exactly as the man page defines it: each entry starts with its length,
  then the returned-attributes bitmap, then `ATTR_CMN_ERROR` if returned, then the other fields in
  the fixed attribute order, only when returned; variable-length data (the name) is reached through
  an `attrreference`. Without `FSOPT_PACK_INVAL_ATTRS` only returned attributes are packed, so the
  bitmap says exactly where each field is (D-057). `ATTR_CMN_ERROR` reports a per-entry failure
  without failing the whole call.
- **Regular files** (most entries) are measured from the listing alone. **Folders, links, other
  entries, and any entry with an error or missing attributes** are measured with `fstatat(fd,
  name, AT_SYMLINK_NOFOLLOW)`, as the oracle measures them: that gives a folder its own size and
  its device number, which finds mount points and firmlinks (§4) the way `lstat` does, with one
  call per folder (D-057).
- The parser (`scan/attrbuf.rs`) has no `unsafe` code and is unit-tested on every platform, with
  built buffers including malformed ones; the oracle comparison (spec 18) checks the rest.
- **Fallback:** if `getattrlistbulk` fails with `ENOTSUP` or `EINVAL` on a folder (some network and
  third-party filesystems), that folder is listed by the portable backend (D-057).

## 2. Concurrency and limits
- Default threads: logical CPUs, capped at 32. APFS on fast SSDs scales well; **[measure]** whether
  a lower cap is better.
- macOS's default soft open-file limit is only 256. Raise it to `min(hard limit, OPEN_MAX)` at
  startup so workers don't run out of descriptors. At most a quarter of the limit, and never more
  than 256, are kept open for subdirectories (D-057).

## 3. Privacy protection (TCC)
- Since macOS 10.14, folders such as Mail, Messages, Safari data, and parts of `~/Library` need
  **Full Disk Access**. Without it, listing them fails with `EPERM` even for their owner, and macOS
  may show a one-time prompt for Desktop, Documents, and Downloads, asked on behalf of the terminal
  app.
- tmdu records these directories as unreadable with the reason `privacy` (JSON flags `unreadable`
  and `privacy`) and shows them as **`privacy blocked`** (D-060). When any exist, the print header
  counts them, a short note after the list points to the `Privacy blocked folders` section of
  `tmdu --help`, and the explorer's status line says how many; opening one in the explorer shows
  the same explanation in an overlay. The explanation says how to grant access (System Settings →
  Privacy & Security → Full Disk Access → the terminal app, then reopen it). tmdu itself never asks
  for elevated access.

## 4. APFS layout and firmlinks
- Since macOS 10.15 the system is split into a read-only **System** volume, mounted at `/`, and a
  **Data** volume mounted at `/System/Volumes/Data`. **Firmlinks** (listed in
  `/usr/share/firmlinks`) make Data folders appear inside `/`: `/Users`, `/Applications`, `/Library`,
  `/private`, `/usr/local`, and others.
- Scanning `/` would therefore count the Data volume twice: once through the firmlinks, and once
  through `/System/Volumes/Data`. tmdu enters the firmlinked folders and **skips
  `/System/Volumes/Data`**, marking it `duplicate view of /`, so paths appear where users know
  them. Data-volume content that no firmlink reaches is small (system caches) and is noted in the
  summary.
- The System and Data volumes, and the other volumes of the same **APFS volume group** (Preboot, VM,
  Update), count as one filesystem for `-x`; anything else under `/Volumes` is another filesystem.
  `/Volumes/Macintosh HD` is a symlink to `/` and is never followed.
- **The portable backend** (D-044) recognizes the volume group by where each volume is mounted
  (`statfs` `f_mntonname`): `/` or anything under `/System/Volumes/` is part of `/`. It classifies
  other volumes by `f_fstypename` and `MNT_LOCAL`: `devfs`, `autofs`, and `fdesc` are virtual;
  `nfs`, `smbfs`, `afpfs`, `webdav`, `ftp`, `cifs`, and anything not local are network.
- **Clones:** APFS clones share blocks; each clone counts in full (spec 06 §3). **Purgeable space**
  and local Time Machine snapshots are not visible to a directory scan and are not shown.

## 5. Cloud files and special flags
- iCloud Drive's evicted files are "dataless": `ATTR_CMN_FLAGS` includes `SF_DATALESS`. Reading their
  attributes does not download them, and tmdu never reads data. They show their true allocation
  (near zero) as disk usage and are flagged `cloud placeholder`.
- Files with the `UF_COMPRESSED` flag (HFS+ and APFS transparent compression) show their compressed
  allocation as disk usage, which is correct.

## 6. HFS+ and others
- HFS+ supports `getattrlistbulk` too. Hard links on HFS+ (Time Machine backups on HFS+ use
  directory hard links) are counted once by file id. A directory hard link is never descended twice:
  directory file ids already seen are skipped.
- exFAT, FAT, SMB, and NFS volumes may not support every attribute; `ATTR_CMN_RETURNED_ATTRS` says
  which ones came back, and missing sizes fall back to `fstatat`.

## 7. Build
- One **universal binary**: `aarch64-apple-darwin` and `x86_64-apple-darwin` built on Apple Silicon
  and joined with `lipo`, then ad-hoc signed (`codesign -s -`), which Apple Silicon requires to run
  any binary. Deployment target macOS 11.0 (`MACOSX_DEPLOYMENT_TARGET=11.0`).
- The system allocator is good on macOS; `mimalloc` only if measured (D-023).
