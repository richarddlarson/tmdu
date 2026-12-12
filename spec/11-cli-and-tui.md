# 11 — Command Line, Print Mode, and the Explorer

The same on every platform (N-5). Decisions: D-008 (modes), D-009 (sizes), D-021 (progressive
scanning), D-046 (print mode details), D-050 and D-051 (explorer details). Rendering details are in
spec 10.

## 1. Command line

```
tmdu [OPTIONS] [PATH]

  PATH                        folder to scan (default: the current folder)

Mode
  -p, --print                 print one picture and exit (automatic when output is not a terminal)
      --json[=FILE]           write the scan as JSON to FILE (standard output if FILE is - or omitted)
      --json-depth <N>        in JSON, leave out children below depth N (totals are kept)

Display
  -s, --style <STYLE>         auto | shaded | boxes | list            [default: auto]
  -c, --color-by <MODE>       top | ext                               [default: top]
      --color <WHEN>          auto | always | never                   [default: auto]
      --color-depth <DEPTH>   auto | truecolor | 256                  [default: auto]
      --box-depth <N>         nesting levels in the box style, 1–6    [default: 1]
  -d, --depth <N>             nesting levels drawn in the shaded style [default: all]
      --si                    decimal units (kB, MB, GB) instead of KiB, MiB, GiB
  -W, --width <COLS>          print mode: width            [default: terminal width, or 100]
  -H, --height <ROWS>         print mode: map height       [default: fits the terminal, or 24]
  -n, --top <N>               print mode: rows in the list [default: 12]

Scanning
      --apparent              apparent sizes instead of disk usage
  -x, --one-file-system       stay on the starting filesystem
      --network               also scan network filesystems met below PATH
      --all-mounts            also scan image-backed mounts (squashfs, overlay)
  -j, --threads <N>           worker threads               [default: logical CPUs, at most 32]
      --backend <BACKEND>     auto | portable              [default: auto]

Other
      --credits               show third-party licenses and exit
  -h, --help                  show help (--help shows more than -h)
  -V, --version               show the version, target, and backend
```

- `--json` takes its file only as `--json=FILE`, so in `tmdu --json PATH` the PATH is the folder to
  scan (D-036).
- `-h` gives the short help above; `--help` adds a description and the notes below. Help lines are
  at most 100 columns wide. `-V` prints `tmdu <version> (<target triple>, <backend> backend)`
  (D-038).
- `--style auto` means shaded with color, boxes without color; with no color, `--style shaded`
  draws boxes too.
- `-W` accepts 20 to 1,000, `-H` 2 to 1,000, and `-d` at least 1 (D-046).
- `--json` and `--print` together are an error; `--json` implies no explorer.
- Environment: `NO_COLOR` (any non-empty value) acts as `--color never` unless `--color always` is
  given; `COLORTERM`, `TERM`, and the others in spec 12 §2 inform `--color-depth auto`.
- The long help explains disk usage vs. apparent size, hard links, clones and shared blocks, mount
  handling, and the platform notes users ask about: a `Privacy blocked folders (macOS):` section
  (Full Disk Access, D-060) and a `Windows:` section (elevation).

## 2. Choosing the mode
1. `--json` → JSON mode (§6).
2. `--print`, or standard output is not a terminal, or standard input is not a terminal → print mode.
3. Otherwise → the explorer (on Windows, only if the console accepts escape sequences; otherwise
   print mode, spec 12 §5).

## 3. Print mode
- While scanning, if standard error is a terminal, a one-line progress indicator is written there
  (`scanning… 123,456 entries  <recent path>`), refreshed 10 times a second, and erased at the end.
- Output, top to bottom:
  1. **Header** (bold): `<path>  ·  <size>  ·  <files> files  ·  <dirs> dirs  ·  <seconds>s`, plus
     `  ·  <n> unreadable`, `  ·  <n> privacy blocked`, and `  ·  <n> mounts skipped` when
     non-zero. Seconds have one decimal; counts of 1 are singular (`1 file`, `1 dir`); a path too
     long for the width is shortened from the left with `…` (D-046). When those counts don't fit,
     they go on a second bold line (D-060).
  2. **Map** in the chosen style, unless `--style list`; `(empty)` instead for an empty folder or
     one of size 0. Height: `-H`, otherwise
     `max(8, min(terminal rows − list rows − 4, ⌊width × 0.42⌋))` on a terminal, or 24 when not.
  3. **List** of the top `-n` items (spec 10 §6), or in extension mode the top extensions with their
     file counts (files without an extension together as `(none)`).
  4. `  … <n> more items (<size>)` (or `extensions`; singular for one) in gray, when the list was
     cut.
  5. **Notes** in gray, one short line each, wrapped to the width: what the scan couldn't count and
     where `--help` explains it. Today only
     `  Privacy blocked: see "Privacy blocked folders" in tmdu --help to include them.` (D-060).
     Long explanations are never printed here; they belong in `--help` and the explorer's overlays.
- Width: `-W`, otherwise the terminal width, or 100 when not a terminal.
- When the output is piped, the picture is written once with no cursor movement, so it can be saved
  or pasted. A closed pipe (for example `| head`) ends tmdu quietly with exit code 0.
- The progress line uses only carriage returns and spaces, so it works on any console (D-046).

## 4. The explorer

### Layout (top to bottom)
| Row(s) | Content |
|--------|---------|
| 1 | **Header** (background `(35, 38, 52)`, bold): the current path on the left (shortened from the left with `…` if needed); on the right, while scanning, the whole scan's `scanning… <entries> · <size> · <elapsed>s · <rate>/s`, and after, the current folder's `<size> · <files> files` (D-050). |
| map rows | The map (shaded or boxes). |
| 1, optional | Extension legend (extension mode, shaded style). |
| list rows | The bar list, scrolled to keep the selection visible. |
| 1 | **Status line** (background `(35, 38, 52)`): the hovered tile's path, else the selected item's: `<path below the current folder>  <size>  <percent>%` (one decimal), for readable folders `  <files> files  <dirs> dirs`, then `  · <flag>` for each flag (`privacy blocked, ⏎ explains` for a privacy-blocked folder, D-060) and `  · scanning…`; or a short message (D-050); or, after `y`, `copied: <full path>` or `copied through the terminal: <full path>`, the path shortened from the left (D-074). |
| 1 | **Key hints** in gray: `↑↓ select  ⏎/→ open  ⌫/← back  s style:<style>  c color:<mode>  v view:<view>  y copy  ? help  q quit` (`+/- depth:<n>` replaces the color hint in the box style), cut to the width. |

- **Views** (`v` or Tab cycles): *map + list* (list rows = `min(items, max(4, body ÷ 3))`, the map
  takes the rest), *map only*, *list only*.
- A terminal smaller than 30 × 8 shows only "terminal too small".
- If the current folder is empty or has size 0, the map area says `(empty)`.
- In extension mode the list still shows the folder's items, with gray swatches and bars; the
  legend row shows the extensions (D-050).
- `--style list` starts in the *list only* view, `--style boxes` in the box style colored by
  top-level item. `-W`, `-H`, and `-n` apply only to print mode.
- Without color only bold is used: the selected row is bold and marked `▶`, and the selected box's
  outline and labels are bold; `s` then says the shaded style needs color (D-050).

### Keys
| Key | Action |
|-----|--------|
| `↑` `k` / `↓` `j` | Previous / next item |
| `PgUp` / `PgDn` | Up / down by a page of list rows |
| `Home` `g` / `End` `G` | First / last item |
| `Enter` `→` `l` | Open the selected folder |
| `Backspace` `←` `h` `u` | Back to the parent folder, with the previous selection restored |
| `s` | Switch style: shaded ⇄ boxes (switching to boxes sets the color mode to top-level) |
| `+` `=` / `-` `_` | Box style: more / fewer nesting levels (1–6) |
| `c` | Shaded style: color by top-level item ⇄ by extension (in the box style: a message to press `s`) |
| `a` | Disk usage ⇄ apparent size (both are always recorded, so no rescan) |
| `v` `Tab` | Cycle views |
| `y` | Copy the full path of the item the status line describes (the hovered one, else the selected one) to the clipboard, not the selection (D-074, D-075, D-078, spec 12 §7); beta (D-076) |
| `o` | Show the item the status line describes in the system's file manager, selected in its folder ("open file location"; D-079, spec 12 §8); beta |
| `?` | Help overlay listing keys and mouse actions; any key closes it (overlays, D-060) |
| `q` `Esc` `Ctrl-C` | Quit (also cancels a running scan) |

Opening a file, an empty folder, or an unreadable folder shows a message instead ("not a folder",
"empty folder", "unreadable folder"). Opening a privacy-blocked folder shows the `Privacy blocked
folders` overlay instead. Going back from the scan root shows "at the starting folder". When a scan
ends with privacy-blocked folders, the status line says `<n> folders privacy blocked: open one to see
why`. `y` on a path that isn't valid text or has control characters says `can't copy: …` instead of
copying it; a copy says `copied: <path>`, `copied through the terminal: <path>`, or `sent to the
terminal (may be ignored): <path>` (D-075). `o` says `showing in Explorer: <path>`, `showing in
Finder: <path>`, `showing in the file manager: <path>`, or `showing its folder: <path>`, or why
it can't (`nothing to show`, `can't show over SSH: …`, `can't show: no display`, `can't show:
tmdu is running as root`, `can't show: the file manager didn't open`; D-079). Messages stay until
the next key or click; the full list is in D-050, D-060, D-074, D-075, and D-079. Quitting
exits with code 0.

**Overlays** (D-060): the key help and every explanation are drawn the same way, as a titled box in
the middle of the screen in the status line's colors, the text wrapped to fit, ending with
`Press any key to close.` Any key closes an overlay and does nothing else; clicks are ignored while
one is open. An explanation's text is the same as its `--help` section.

### Mouse
| Action | Result |
|--------|--------|
| Move over the map | The status line shows the deepest item under the pointer |
| Click a tile or list row | Select its top-level item |
| Double-click (two clicks on the same item within 400 ms) | Open it |
| Right-click | Back |
| Wheel | Previous / next item |

A click on a "+N more" or rest tile, or on a box outline, does nothing; hovering one shows the
selection. A click also moves the hover to where it was made. A key that moves the selection (or
the wheel) ends the hover, so the status line, `y`, and `o` follow the selection until the pointer
moves again (D-080). When the selected item is too small
for its own tile, the rest tile or "+N more" box it is in stays lit (D-050).

### Progressive scanning (D-021)
- The explorer appears as soon as the terminal is set up, before any results, and redraws at most
  20 times a second while records arrive.
- Folders still being scanned show `scanning…` in the list's count column, and their sizes grow
  live. The selection follows the selected item (not the row number) as the order changes.
- Navigation works throughout. When the scan finishes, the header switches to totals.

### Behavior details
- Layouts are cached per (folder, size, style, mode, depth) and rebuilt only when one of those changes
  or the folder's data changes; selection and hover only re-encode the cells. While the folder is
  still being scanned its layout is rebuilt at most every `max(50 ms, 4 × the last build's time)`,
  and each loop turn merges scan records for at most 25 ms (D-051).
- Resizing redraws at the new size at once.
- The terminal is always restored (raw mode off, main screen, cursor and mouse reporting reset) on
  exit, on Ctrl-C, and on panic.

## 5. Help text
`tmdu --help` and the `?` overlay use the same key and mouse tables as above. Man page and shell
completions (bash, zsh, fish, PowerShell, elvish) are generated from the clap definitions by `cargo
xtask` and shipped in the release archives and packages (spec 16).

## 6. JSON output
Written by a small streaming writer (no `serde`), UTF-8, one object on one line (D-043), shown
formatted here:

```json
{
  "tmdu": "0.1.0",
  "root": "/home/alex",
  "started": "2026-12-04T10:15:00Z",
  "duration_ms": 1234,
  "backend": "linux",
  "totals": { "entries": 5902, "files": 5866, "dirs": 36, "errors": 0, "mounts_skipped": 0 },
  "tree": {
    "name": "alex", "kind": "dir", "disk": 131072, "apparent": 130000,
    "files": 5866, "dirs": 36,
    "children": [
      { "name": "notes.md", "kind": "file", "disk": 12288, "apparent": 12000 }
    ]
  }
}
```

- `kind` is `dir`, `file`, `symlink`, or `other`. `flags` (omitted when empty) uses the flag names
  of spec 06: `unreadable`, `privacy`, `hard link`, `cloud placeholder`, `virtual`, `image`,
  `network`, `other filesystem`, `duplicate view`.
- Children are ordered by the active size (disk usage, or apparent with `--apparent`), descending,
  ties by name.
- A name that is not valid Unicode is written with `?` replacements in `name` plus `name_raw`: an
  array of its bytes (Linux, macOS) or UTF-16 code units (Windows), so nothing is lost.
- `started` is UTC in RFC 3339, formatted without a date library.
- `files` and `dirs` count everything below a directory, not the directory itself; `entries` is
  their sum for the root. `errors` counts unreadable directories plus entries whose metadata could
  not be read (D-042).
- Every directory within `--json-depth` has `children`, even if empty; `--json-depth N` leaves out
  the children of directories at depth N, the root being depth 0. The root's `name` is the last
  component of the absolute starting path. Strings also escape DEL, C1 controls, and bidirectional
  controls as `\uXXXX` (D-043).

## 7. Exit codes and errors
| Code | Meaning |
|------|---------|
| 0 | Success, including scans with unreadable entries (they are reported, not failures) |
| 1 | The output could not be written (for example `--json=FILE` in a folder that doesn't exist) (D-043) |
| 2 | Usage error, or the starting path can't be read or isn't a folder |
| 130 | Interrupted (Ctrl-C) in print or JSON mode |

Errors go to standard error as `tmdu: <message>`, with the path, in plain language.
