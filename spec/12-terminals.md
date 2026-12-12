# 12 — Terminals Across Platforms

tmdu must look and behave the same everywhere (N-5). Terminals are where platforms really differ, so
this document lists what tmdu needs, how it detects it, and what it falls back to. Decision: D-019.

## 1. What tmdu needs
| Feature | Used for | Fallback |
|---------|----------|----------|
| 24-bit color | Shaded style at full quality | 256 colors (§2) |
| 256 colors | Shaded style, slightly banded | No color → box style |
| Unicode `▀`, box drawing, `▏…█`, `…`, `■` | All styles | Required (all supported terminals and default fonts have them) |
| Alternate screen, cursor movement | Explorer | Print mode only |
| Mouse reporting (SGR) | Hover, click | Keyboard only (always works) |
| Synchronized updates (mode 2026) | Flicker-free redraws | Ignored harmlessly where unsupported |
| Clipboard sequence (OSC 52) | Copying a path (`y`) over SSH, or where the system clipboard can't be set (§7) | Asked first (DA1, XTGETTCAP `Ms`); ignored where unsupported, and the message says whether the terminal confirmed it |

## 2. Color depth detection (`--color-depth auto`)
In order; the first rule that applies wins (clarified by D-048):
1. `--color never`, or `NO_COLOR` set (and not `--color always`) → **none**.
2. `--color auto` and output not a terminal → **none** (print mode then uses the box style).
3. `COLORTERM` is `truecolor` or `24bit` → **24-bit**.
4. `TERM` ends in `-direct`, or `TERM_PROGRAM` is `iTerm.app`, `WezTerm`, `ghostty`, `vscode`, or
   `WT_SESSION` is set (Windows Terminal), or `TERM` is `xterm-kitty` or `alacritty` → **24-bit**.
5. `TERM_PROGRAM` is `Apple_Terminal` → **256** (macOS Terminal.app has no 24-bit color).
6. On Windows with virtual-terminal processing enabled (§5) → **24-bit** (the Windows 10 1809+
   console supports it). If it can't be enabled on a console → **none**, unless `--color always`.
7. `TERM` contains `256color` → **256**.
8. Otherwise → **256** (nearly universal today); `TERM=dumb` with `--color auto` → **none**.

`--color-depth truecolor|256` overrides steps 3–8.

## 3. Known terminals
| Terminal | Platform | Depth | Notes |
|----------|----------|-------|-------|
| Windows Terminal | Windows | 24-bit | Full support, including mouse and synchronized updates |
| Console host (conhost) | Windows | 24-bit | Windows 10 1809+; no synchronized updates, so moving the selection in the shaded map shows a brief repaint (R-032) |
| Terminal.app | macOS | 256 | No 24-bit color; the shaded style is slightly banded, or users may prefer boxes |
| iTerm2, WezTerm, Ghostty, kitty, Alacritty | macOS, Linux | 24-bit | Full support |
| GNOME Terminal / VTE, Konsole, xterm | Linux | 24-bit | Full support (xterm: 24-bit since patch 331) |
| tmux, screen | any | as configured | tmux passes 24-bit color with `Tc`/`RGB` set; detection reads its `TERM` |
| VS Code, JetBrains terminals | any | 24-bit | Full support |
| SSH sessions | any | the local terminal's | Over slow links, the box style sends far less data (spec 13 §2) |

## 4. Unicode and width
- All output is UTF-8.
- Width follows `unicode-width` (spec 10 §8). East Asian ambiguous-width characters are treated as
  narrow; tmdu's own drawing characters are all unambiguous in common fonts.
- The default fonts of each platform (Cascadia Mono and Consolas on Windows, SF Mono and Menlo on
  macOS, DejaVu Sans Mono and Ubuntu Mono on Linux) contain every character tmdu draws.

## 5. Windows console specifics
- At startup the explorer enables virtual-terminal processing (`ENABLE_VIRTUAL_TERMINAL_PROCESSING`)
  through `crossterm`; if that fails (a very old console), tmdu falls back to print mode with no
  color.
- The output code page is left alone: Rust's standard output writes to a console as UTF-16
  (`WriteConsoleW`), so every character shows whatever the code page (D-051). The embedded manifest
  declares UTF-8 as the active code page (spec 09 §10).
- Input (keys, mouse, resize) comes from the console input API through `crossterm`, which works in
  both Windows Terminal and conhost.

## 6. Platform differences users can see
These are the only intended differences; everything else must match (N-5).
- **Colors:** Terminal.app shows 256 colors instead of 24-bit.
- **Paths:** shown in each platform's form (`C:\Users\…` vs `/home/…`).
- **Messages that only apply on one platform:** macOS Full Disk Access (spec 08 §3), Windows
  elevation (spec 09 §5).
- **Copying a path (`y`, beta):** on Linux the copied path outlasts tmdu only if a clipboard
  manager runs (§7); Windows and macOS keep it.
- **Showing an item (`o`, beta):** Explorer, Finder, or the desktop's file manager (§8); on Linux
  a file manager without the D-Bus interface opens the folder without selecting the item, and as
  root tmdu refuses on Linux and macOS but not on Windows.
- **What can be measured:** alternate data streams on Windows (spec 09 §3) and btrfs compression on
  Linux (spec 07 §5) are not visible.

## 7. Clipboard (D-074, D-075, D-078; beta, D-076)
`y` in the explorer copies a full path. tmdu tries, in order:
1. **The system clipboard**, unless tmdu runs over SSH (`SSH_CONNECTION`, `SSH_CLIENT`, or
   `SSH_TTY` set), where it would be the remote computer's:
   | System | How |
   |--------|-----|
   | Windows | The Windows clipboard, through `arboard` |
   | macOS | The general pasteboard, through `arboard` |
   | Linux and other Unix | `wl-copy` (on `PATH`, text on its standard input, output discarded, 2 s limit) if `WAYLAND_DISPLAY` is set; then the X11 `CLIPBOARD` selection through `arboard`, if an X server (or XWayland) is reachable |

   `arboard` is opened at the first copy and kept until the explorer ends. Under X11, tmdu itself
   serves the text to programs that paste; when the explorer ends it hands the text to the
   clipboard manager if one runs (most desktops run one: Cinnamon's `csd-clipboard`, KDE's
   Klipper), so it can still be pasted. Without one, the text is gone when tmdu exits.

   On Linux and other Unix systems tmdu sets only the **clipboard**, which Ctrl+V (Ctrl+Shift+V
   in most terminals) pastes, never the **selection** (X11 `PRIMARY`), which holds the text last
   highlighted with the mouse and which middle-click and Shift+Insert paste (D-078). Clipboard
   managers don't keep the selection, so it would empty when tmdu quits, and setting it would
   replace what the user had highlighted.
2. **The terminal**, with OSC 52: `ESC ] 52 ; c ; <Base64 of the UTF-8 text> BEL`. Windows
   Terminal, iTerm2 (when "Applications in terminal may access clipboard" is on), kitty, WezTerm,
   Ghostty, Alacritty, and foot accept it; xterm only when configured; tmux
   and screen pass it on only when set up to (tmux: `set-clipboard on`). Terminals that don't
   know it ignore it; VTE-based ones (GNOME Terminal, Cinnamon's, Tilix) are among them.

   When this route is expected (over SSH, or on Linux with neither `DISPLAY` nor
   `WAYLAND_DISPLAY`), tmdu asks the terminal once as the explorer starts: `ESC P + q 4d73 ESC \`
   (XTGETTCAP `Ms`; not sent when `TERM_PROGRAM` is `Apple_Terminal`), then `ESC [ c` (DA1). The
   DA1 reply ends the wait, which is at most 1 s. The terminal can copy if its DA1 reply lists
   `52`, or `Ms` was found and starts with OSC 52. Windows doesn't ask.

The status line says which route was taken: `copied: …` (the system clipboard), `copied through
the terminal: …` (the terminal said it can), or `sent to the terminal (may be ignored): …`.

## 8. Showing an item in the file manager (D-079; beta)
`o` in the explorer opens the folder of the item the status line describes in the system's file
manager, with the item selected ("open file location"). tmdu never opens the item itself, so a
program is shown, not started. Nothing is run over SSH, on Linux without a display, or when tmdu
runs as root on Linux or macOS.

| System | How |
|--------|-----|
| Windows | `%SystemRoot%\explorer.exe /select,"<path>"`, not waited for (Explorer's exit code is 1 even when it worked) |
| macOS | `/usr/bin/open -R <path>` (Finder) |
| Linux and other Unix | `dbus-send` → `org.freedesktop.FileManager1.ShowItems` with the item's percent-encoded `file://` URI, reply within 5 s; else `xdg-open <the item's folder>`, without the selection |

Each tool runs without a shell, with nothing connected to its input or output, so it can't read
keys meant for tmdu or write over the explorer. The status line says `showing in Explorer: …`,
`showing in Finder: …`, `showing in the file manager: …`, or `showing its folder: …`.
