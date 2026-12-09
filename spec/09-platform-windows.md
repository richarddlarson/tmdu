# 09 — Windows: Fast Path and Filesystems

How the Windows backend (`scan/windows.rs`) produces the result defined in spec 06. Built in R-008;
where the code differs from this page, D-056 says how and why. Techniques marked **[measure]** are
kept only if benchmarks show a gain (D-024).

## 1. One call lists names and sizes together
- Windows can return each entry's sizes and attributes **in the directory listing itself**, so the
  fast backend never opens or queries individual files.
- Open each directory once with `CreateFileW` on its extended-length path (`\\?\C:\…`, or
  `\\?\UNC\server\share\…`), access `FILE_LIST_DIRECTORY | SYNCHRONIZE`, share mode read, write,
  and delete (so tmdu never blocks other programs), and flags `FILE_FLAG_BACKUP_SEMANTICS |
  FILE_FLAG_OPEN_REPARSE_POINT` (the second makes a directory that turned into a link open as the
  link, not its target).
- List it with `GetFileInformationByHandleEx` and the **`FileIdExtdDirectoryRestartInfo`** /
  **`FileIdExtdDirectoryInfo`** classes into a reusable per-thread buffer of 128 KiB (measured
  from 64 KiB to 1 MiB, D-068; for measuring, builds can set another size with
  `TMDU_LISTING_KIB`, D-066). Each `FILE_ID_EXTD_DIR_INFO` entry has the name, attributes,
  `EndOfFile` (apparent size), `AllocationSize` (disk usage, already accounting for NTFS compression,
  sparse files, and data stored inside the MFT record), the reparse tag, and the 128-bit file id.
- **Fallbacks**, chosen once per volume: `FileIdBothDirectoryInfo` (64-bit file ids; the reparse
  tag is in `EaSize`) where the extended class is not supported, then the portable backend (D-056).
- The records are parsed by `scan/dirinfo.rs`, safe and bounds-checked code that is unit-tested on
  every platform; its offsets are checked against `windows-sys` at compile time.
- Extended-length paths avoid the 260-character `MAX_PATH` limit and the cost of Win32 path
  normalization. Paths are shown without the `\\?\` prefix.
- **Subdirectories open relative to the parent's handle** (`NtCreateFile` with a root directory,
  the Windows equivalent of `openat`; at most 256 handles kept, D-067) instead of by full path:
  faster or equal in 14 of 16 comparisons over two runs, by up to 18% (spec 13 §6). Deep chains stay slower than on Linux, as
  Windows itself spends time per open that grows with depth. The starting folder, and directories whose parent kept no
  handle, are opened by full path.

## 2. Reparse points: which are links
- An entry with `FILE_ATTRIBUTE_REPARSE_POINT` is treated as a **link** (kind `symlink`, never
  followed) only if its reparse tag is a **name surrogate** (`IsReparseTagNameSurrogate`): symbolic
  links, junctions, and volume mount points. Volume mount points are therefore never entered; each
  volume is scanned on its own.
- Reparse points that are **not** name surrogates are ordinary files or folders with special storage,
  and are counted normally: cloud files (`IO_REPARSE_TAG_CLOUD_*`, OneDrive), Data Deduplication
  (`IO_REPARSE_TAG_DEDUP`), Windows Overlay Filter compression (`IO_REPARSE_TAG_WOF`, used by
  CompactOS), and app execution aliases are reported as what they are.

## 3. Sizes and their quirks
- **A folder's own size** comes from `FileStandardInfo` on the handle opened to list it, not from
  its parent's listing, so it matches the oracle (D-056).
- `AllocationSize` is the space NTFS has allocated for the file's main data stream. Tiny files whose
  data fits inside the MFT record show 0, which is correct: they use no extra clusters.
- **Alternate data streams** (for example `Zone.Identifier` on downloads) are not included: listing
  them needs a call per file. They are usually tiny; this is documented in the help text.
- NTFS updates the sizes in directory entries lazily: for a file with several hard links, only the
  entry the file was last changed through is current, and a file being written may show its old size
  until it is closed. The oracle (§6) reads the file's own record and may differ in those cases;
  the oracle tests create their fixtures before scanning so they are unaffected.
- **Files compressed by the Windows Overlay Filter** (used by Compact OS and `compact.exe /exe`)
  are listed with an allocation of 0, as their data is kept in a stream the listing doesn't
  count, and the filter hides their reparse point from listings; the file's own record reports
  the compressed size (measured, spec 13 §6). A file listed with data but no allocation (never a
  plain file: even a few bytes inside the MFT record are listed as allocated), and not a cloud
  placeholder, is opened relative to its folder for attributes, and its `FileStandardInfo` is
  used, as the oracle does (D-068). NTFS compression (LZNT1) is listed correctly.

## 4. Hard links
- The listing has no link count, so on volumes that support hard links (`FILE_SUPPORTS_HARD_LINKS`
  from `GetVolumeInformationByHandleW`) every file's id goes into the dedupe set (spec 05 §4). The
  target is about 12 bytes per file (spec 13 §2). An id that fits in 64 bits on the scan's volume
  (every NTFS id) is kept as those 8 bytes, exactly; others (ReFS's 128-bit ids) keep their full
  identity (D-068). Full 32-byte identities measured 122.7 to 129.6 bytes per entry on
  `realistic-1m` (spec 13 §6).
- This matters on system drives: `C:\Windows\WinSxS` hard-links many gigabytes into
  `C:\Windows\System32`, and counting both would badly overstate usage.
- FAT, FAT32, and exFAT have no hard links, so the set is not used there.

## 5. Privileges and protected places
- **Elevated runs (D-033):** enable `SeBackupPrivilege` with `AdjustTokenPrivileges` once per
  process; only an elevated token holds it, and otherwise the call changes nothing (D-056). Together with `FILE_FLAG_BACKUP_SEMANTICS`, this lets tmdu list folders
  whose permissions exclude administrators (such as `System Volume Information`). tmdu never asks for
  elevation itself.
- `pagefile.sys`, `hiberfil.sys`, and `swapfile.sys` are locked, but directory listings still
  report their sizes, so they are shown correctly.
- `$Recycle.Bin` contents are listed under their per-user folder names.
- **Cloud files:** OneDrive placeholders (`FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`,
  `FILE_ATTRIBUTE_RECALL_ON_OPEN`, `FILE_ATTRIBUTE_OFFLINE`) are flagged `cloud placeholder`. Listing a
  folder never hydrates its files, and tmdu never opens them, so nothing is downloaded.

## 6. The oracle on Windows
The portable backend (spec 06 §7) uses `std::fs::read_dir` and `symlink_metadata`, and for disk
usage and identity opens each file with access `FILE_READ_ATTRIBUTES` only (plus
`FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS`), which reads no data and doesn't hydrate
cloud files, then queries `FileStandardInfo` (`AllocationSize`, `EndOfFile`, `NumberOfLinks`),
`FileAttributeTagInfo` (attributes and reparse tag), and `FileIdInfo`. An entry it can't open even
for attributes gets its listed size as both sizes and no identity; without `FileIdInfo` (FAT) there
is no dedupe (D-045).

## 7. Filesystem notes
| Filesystem | Notes |
|------------|-------|
| **NTFS** | All of the above. Compressed and sparse files show their real allocation. |
| **ReFS** (including Dev Drive) | 128-bit file ids (`FileIdExtdDirectoryInfo` is required). Block cloning shares blocks between files; each counts in full (spec 06 §3). |
| **exFAT, FAT32** | No file ids or hard links; allocation is rounded to the cluster size by the filesystem. Uses the `FindFirstFileExW` fallback if needed. |
| **Network drives and UNC paths** | The starting path may be a network share; it is scanned like any volume, with more threads **[measure]**. |

## 8. Concurrency
- Default threads: logical CPUs, capped at 32. Directory listing on NTFS scales with threads on
  SSDs: on 4-CPU runners, 4 threads are 3.3× faster than one on `realistic-1m`; 8 or 16 gained up
  to 7% there and lost up to 11% on `hardlinks-50k` (spec 13 §6), so the default stays.
  **[measure]** on real hardware with more cores, and for network shares.

## 9. Later: reading the NTFS master file table (R-013)
The fastest Windows disk tools read the NTFS **master file table** (`$MFT`) directly instead of
listing directories: one long sequential read gives every file's name, parent, sizes, and links.
When tmdu runs elevated and scans a whole local NTFS volume (or a large part of one), it could:
1. open the volume (`\\.\C:`), read `FSCTL_GET_NTFS_VOLUME_DATA`, and find the `$MFT`'s extents
   with `FSCTL_GET_RETRIEVAL_POINTERS`;
2. read the MFT in large sequential chunks, apply each record's update-sequence fixups, and skip
   records not in use;
3. parse `$FILE_NAME` (parent reference and name; skip DOS-only 8.3 names), unnamed `$DATA` (resident
   or allocated and real sizes), `$ATTRIBUTE_LIST` (records spread over extension records), and
   `$REPARSE_POINT`; several `$FILE_NAME`s are hard links of one file;
4. rebuild the tree from parent references and run the normal merge.
It must produce the same tree as the oracle on the test fixtures and fall back to the normal backend
on any inconsistency. It is a large, separate piece of work, done only after 1.0.

## 10. Build
- Targets `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`, with the C runtime linked
  statically (`-C target-feature=+crt-static`, D-007). `cargo xtask dist` sets it in `RUSTFLAGS`
  and fails if the built `tmdu.exe` imports any C runtime DLL (`VCRUNTIME*`, `MSVCP*`,
  `ucrtbase.dll`, `api-ms-win-crt-*`) (D-073).
- An application manifest is embedded through the linker (`/MANIFEST:EMBED /MANIFESTINPUT:…`, no
  extra crate), declaring `longPathAware`, the UTF-8 active code page, and Windows 10 compatibility.
- Console handling (UTF-8 output, virtual-terminal sequences, mouse input) is in spec 12 §5.
