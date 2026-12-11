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
| Clipboard sequence (OSC 52) | Copying a path (`y`) over SSH, or where no clipboard tool works (§7) | Ignored where unsupported; the message says the copy went through the terminal |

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
- **Copying a path (`y`):** each system's own clipboard tool does it (§7); on Linux one must be
  installed (`wl-copy`, `xclip`, or `xsel`), or the terminal must allow OSC 52.
- **What can be measured:** alternate data streams on Windows (spec 09 §3) and btrfs compression on
  Linux (spec 07 §5) are not visible.

## 7. Clipboard (D-074)
`y` in the explorer copies a full path. tmdu tries, in order:
1. **The system's clipboard tool**, unless tmdu runs over SSH (`SSH_CONNECTION`, `SSH_CLIENT`, or
   `SSH_TTY` set), where it would fill the remote computer's clipboard:
   | System | Tool | Input |
   |--------|------|-------|
   | Windows | `%SystemRoot%\System32\clip.exe` (never from `PATH`) | UTF-16LE with a byte-order mark |
   | macOS | `/usr/bin/pbcopy`, with `LC_CTYPE=UTF-8` | UTF-8 |
   | Linux and other Unix | `wl-copy` if `WAYLAND_DISPLAY` is set; `xclip -selection clipboard`, then `xsel --clipboard --input`, if `DISPLAY` is set; found on `PATH` | UTF-8 |

   The text is the tool's standard input, its output and errors are discarded (so it can't draw
   over the explorer), and it counts only if it exits with success within 2 s; otherwise it is
   stopped and the next is tried. `wl-copy`, `xclip`, and `xsel` keep serving the clipboard in
   the background after they exit, as they always do.
2. **The terminal**, with OSC 52: `ESC ] 52 ; c ; <Base64 of the UTF-8 text> BEL`. Windows
   Terminal, iTerm2 (when "Applications in terminal may access clipboard" is on), kitty, WezTerm,
   Ghostty, Alacritty, and foot accept it; xterm only when configured; tmux
   and screen pass it on only when set up to (tmux: `set-clipboard on`). Terminals that don't
   know it ignore it.

The status line says which route was taken: `copied: …` or `copied through the terminal: …`.
