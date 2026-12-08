# 10 — Rendering

How a folder becomes characters on screen. Everything here is identical on every platform; only the
color depth differs by terminal (spec 12). The mockups in `img/` show the target. Decisions: D-016
(shaded), D-017 (boxes), D-018 (list), D-019 (color), D-032 (text safety), D-046 (print details),
D-047 (256 colors), D-049 (internals).

All rendering produces a **frame**: a grid of cells, each with a grapheme, a foreground color, a
background color, and a bold flag. Colors are 24-bit RGB inside the renderer and are converted to the
terminal's depth only when the frame is written (§9).

## 1. Squarified layout
Used by both styles (Bruls, Huizing, and van Wijk's squarified treemap).
- **Input:** sizes, positive and sorted descending, and a rectangle `(x, y, w, h)` in floating point.
- **Algorithm:** scale sizes to areas (`area = size × w × h / total`). Repeatedly start a row with
  the next item and keep adding items while the row's worst aspect ratio does not get worse, where
  `worst(row) = max(side² × largest / sum², sum² / (side² × smallest))` and `side = min(w, h)`.
  Lay the row along the shorter side: if `w ≥ h`, as a column at the left of width `sum / h`, items
  stacked top to bottom; otherwise as a row at the top of height `sum / w`, items left to right. Then
  shrink the rectangle and continue.
- **Exact edges:** rectangles are stored by their edges (D-049). Each item's size within a row is `extent × area / row_sum`, except the last item,
  which takes whatever remains (`start + extent − position`), and the last row takes the whole
  remaining rectangle. Neighbors therefore share exactly the same floating-point edge, so rounding
  both sides gives the same pixel and tiles never overlap or leave gaps.
- **Rounding:** a tile covers pixels `[round(x), round(x + w))` × `[round(y), round(y + h))`. A tile
  that rounds to zero width or height is not drawn.
- **Property tests (spec 18):** areas are proportional to sizes within rounding; tiles never
  overlap; tiles cover the rectangle exactly; output is deterministic.

## 2. Shaded style: the pixel canvas
- The canvas is `W × 2H` pixels for a map area of `W × H` cells. Because a cell is about twice as tall
  as it is wide, half-cell pixels are close to square, so the layout runs in plain pixel coordinates
  with no aspect correction.
- Each pixel stores a color, the index of the top-level item it belongs to, and the deepest node
  drawn there (for hover and clicks, spec 11 §4).
- **Recursion:** start at the current folder with the full canvas, depth 0, and surface coefficients
  `s = [0, 0, 0, 0]`. For each node:
  1. Round its rectangle; stop if empty.
  2. Add its ridge to `s` (§3) with height `h_d = 0.7 × 0.85^d`.
  3. Record depth-1 and depth-2 rectangles for labels.
  4. If the node has no children, its children total 0, depth ≥ the depth limit (`-d`, default
     unlimited but never more than 256, spec 17 §2), or its rounded area ≤ 1 pixel, **paint** it as a
     leaf (§3).
  5. Otherwise take children in size order while `child.size × scale ≥ 0.5` pixels (where `scale =
     w × h / total`). The remaining children are lumped into one **rest tile** placed last. Lay out
     the kept children plus the rest tile (§1) and recurse into each kept child at depth `d + 1`.
     Paint the rest tile as a leaf with its own ridge; at depth 1 it also gets the top-level seam
  (§3).
- **Colors by mode (§7):**
  - *Top-level mode:* each depth-1 item `i` takes `PALETTE[i]` for `i < 12`, otherwise `OTHER`;
    everything below inherits its top-level color. The depth-1 rest tile is `OTHER`.
  - *Extension mode:* each painted file takes its extension's color; folders painted as leaves and
    rest tiles are `OTHER`.
- Pixels left unpainted (only possible through rounding at the edges) are `EMPTY`.

## 3. Cushion shading
For each node rectangle `(x, y, w, h)` with ridge height `h_d`, add a parabolic ridge in each axis:

```
s[1] += 4·h_d·(2x + w) / w      s[0] −= 4·h_d / w        (x direction)
s[3] += 4·h_d·(2y + h) / h      s[2] −= 4·h_d / h        (y direction)
```

When painting a leaf, for each pixel center `(X, Y) = (px + 0.5, py + 0.5)`:

```
nx = −(2·s[0]·X + s[1])          ny = −(2·s[2]·Y + s[3])
cos = (nx·Lx + ny·Ly + Lz) / sqrt(nx² + ny² + 1)
v   = 0.40 + 0.75·cos   if cos > 0,   else 0.40
pixel = (min(255, ⌊r·v⌋), min(255, ⌊g·v⌋), min(255, ⌊b·v⌋))
```

with the light `L = normalize(−1, −1, 10)` (from the upper left). The floor of 0.40 and gain of 0.75
are tone mapping: they keep large tiles in their color instead of darkening toward the edges.

**Seams:**
- After painting a leaf whose pixel rectangle is at least 3 × 3, multiply its rightmost column and
  bottom row by 2/3 (integer: `c × 2 / 3`).
- After all painting, for every depth-1 rectangle at least 2 × 2, multiply its rightmost column and
  bottom row by 2/5 (`c × 2 / 5`). This separates top-level items even when colors don't (extension
  mode).

## 4. Shaded style: cells and labels
- **Half-block encoding:** cell `(col, row)` shows pixels `(col, 2·row)` (upper) and `(col, 2·row+1)`
  (lower). If they are equal: a space with that background. Otherwise: `▀` with foreground = upper,
  background = lower.
- **Selection dimming** (explorer): pixels whose top-level index is not the selected item become
  `c × 0.33 + 10` per channel. The selected item stays at full brightness.
- **Labels** are drawn over the cells, depth-1 rectangles first, then depth-2, each group largest
  first. A cell that already holds label text is never overwritten.
  - The label area of a rectangle is the cell rows lying fully inside it: rows `⌈y0/2⌉` to
    `⌊y1/2⌋ − 1`, columns `x0` to `x1 − 1`. Padding: 1 column on the left if the width is at least 5,
    and 1 on the right if at least 6.
  - **Depth 1:** needs at least 5 columns after padding. With 2 or more rows: line 1 is the name
    (folders end with `/`), truncated with `…` if needed; line 2 is `"<size> <percent>%"`, or just
    `"<size>"` if that is all that fits, or nothing. **A size or percentage is never truncated.** With
    1 row: `"<name> <size>"` if it fits, otherwise the truncated name. Bold.
  - **Depth 2:** needs at least 8 columns after padding and a label area of at least 24 cells; text is
    `"<name> <size>"` if it fits, otherwise the truncated name, and only if at least 4 characters show.
    Not bold.
  - Placement: the first row of the area (top down) where every cell the label needs is free.
  - **Label colors:** the background stays the cell's own (the average of its two pixels where it was
    a `▀` cell). The foreground is near-black `(15, 15, 15)` if the average luminance
    (`0.299r + 0.587g + 0.114b`) of the label's cells is above 120, otherwise near-white
    `(250, 250, 250)`. Labels of dimmed items are gray `(120, 120, 120)`.
  - Percentages are of the current folder's size, rounded to whole numbers.

## 5. Box style
- **Grid:** the map is `W × H` cells. Lines run through cell centers, so the layout space is
  `(W − 1) × 2(H − 1)` (vertical units are half cells, giving square proportions), and a rectangle
  maps to the grid lines `x0 = round(x)`, `x1 = round(x + w)`, `y0 = round(y / 2)`,
  `y1 = round((y + h) / 2)`. Every drawn rectangle outlines `x0..x1` × `y0..y1`.
- **Lumping:** children whose area would be under 16 layout units (about 4 columns × 2 rows) are
  lumped into one box labeled `"+N more"` and its size, in gray.
- **Nesting:** a box is subdivided when its depth is below the box depth (1 to 6, default 1), it is
  a folder with children, and it is at least 8 columns wide and 5 rows tall. Its children are laid
  out from one row below its top edge (`y0 + 1`), so its title sits on its first inner row,
  overlaying the children's top border line. Each level costs one row.
- **Junctions:** each grid point records which of its four segments (up, down, left, right) carry a
  line; the glyph is:

  | up down left right | glyph | | up down left right | glyph |
  |---|---|---|---|---|
  | only left and/or right | `─` | | down, right | `┌` |
  | only up and/or down | `│` | | down, left | `┐` |
  | up, down, right | `├` | | up, right | `└` |
  | up, down, left | `┤` | | up, left | `┘` |
  | down, left, right | `┬` | | all four | `┼` |
  | up, left, right | `┴` | | | |

- **Ownership:** every cell inside a box (not on its outline) belongs to the deepest box containing
  it, recording that box's top-level index and node, for hover and clicks.
- **Labels:** for a box with at least 2 inner columns and 1 inner row: a subdivided box, or a box with
  1 inner row, gets one line, `"<name> <size> <percent>%"` if it fits, otherwise the truncated name;
  other boxes get the name on the first inner row and `"<size> <percent>%"`, or `"<size>"`, on the
  second. Depth-1 labels and the selected item's labels are bold.
- **Colors:** lines are gray `(95, 95, 95)`. Labels take their top-level item's palette color
  (top-level mode) or light gray `(215, 215, 215)`; "+N more" labels are `(140, 140, 140)`. With no
  color, everything is the terminal's default color.
- **Selection** (explorer): the selected top-level box's outline takes the item's color, bold, and
  every cell inside it gets the background `item_color × 2/9`; its labels are bold. Nothing else is
  dimmed. Without color only the bold remains (D-050).

## 6. The bar list
One row per item of the current folder, in size order. Columns, left to right:

| Column | Width | Content |
|--------|-------|---------|
| swatch | 2 | `█ ` in the item's color (top-level mode) or `OTHER` (extension mode); blank without color |
| name | longest name, capped at 40, at least 8 | name, folders ending in `/`, truncated with `…` |
| size | 1 + 9, right-aligned | formatted size (§8) |
| percent | 7 | `" %5.1f%"` of the current folder, in gray `(170, 170, 170)` |
| bar | the rest, at least 12 (the name narrows to keep it) | one blank column, then the bar, in the item's color, on a track of `(45, 45, 45)` |
| count | 1 + widest count, right-aligned | `"1,234 files"` (`"1 file"`) for folders, `privacy blocked` or `unreadable` if flagged (D-060), the reason for a skipped mount point (`network`, `virtual`, `image`, `other filesystem`, `duplicate view`), `scanning…` while scanning, empty for files; gray `(140, 140, 140)` |

- If the terminal is too narrow for a 4-column bar, the count column is dropped.
- **Bars** are `fraction × width × 8` eighths, rounded: full blocks `█`, then one of
  `▏▎▍▌▋▊▉` for the remainder. Without color, the track is drawn with `·`.
- The **selected row** (explorer) has the background `(55, 60, 85)` and bold text; the bar keeps its
  track. Without color it is bold and marked with `▶` in the swatch column (D-050).

## 7. Colors
- **Palette** (top-level items 1 to 12, and the 12 largest extensions in extension mode):

  | # | RGB | | # | RGB |
  |---|-----|---|---|-----|
  | 1 | (66, 133, 244) blue | | 7 | (255, 112, 67) orange |
  | 2 | (234, 67, 53) red | | 8 | (233, 30, 140) pink |
  | 3 | (52, 168, 83) green | | 9 | (124, 179, 66) lime |
  | 4 | (251, 188, 5) yellow | | 10 | (92, 107, 192) indigo |
  | 5 | (155, 89, 182) purple | | 11 | (161, 125, 110) brown |
  | 6 | (0, 172, 193) cyan | | 12 | (38, 166, 154) teal |

- `OTHER = (150, 150, 150)` for items beyond the twelfth, rest tiles, and unlisted extensions.
  `EMPTY = (28, 28, 28)`.
- **Extension mode:** extensions are the text after the last `.` of a file name, lowercased; names
  starting with their only dot, or ending with one, have no extension (shown as `(none)`).
  Extensions are ranked by total size over the current folder's subtree. The explorer shows a legend
  row: `■ .ext size` for as many as fit.
- A colorblind-safe palette option is R-020.

## 8. Text
- **Sanitizing (D-032):** before display, a name is decoded (UTF-8 on Linux and macOS, WTF-8 on
  Windows); invalid sequences become `?`, as do control characters (C0, DEL, C1), and Unicode
  bidirectional controls (U+061C, U+200E, U+200F, U+202A–U+202E, U+2066–U+2069). Nothing from a file
  name reaches the terminal unsanitized.
- **Width:** measured per grapheme cluster with `unicode-width`: wide (East Asian Wide and
  Fullwidth) graphemes take 2 cells, combining marks 0. A wide grapheme that would be split at the
  edge of an area is replaced by a space.
- **Truncation:** cut at a grapheme boundary so the text plus `…` fits the width.
- **Sizes:** below 1024 bytes, `"<n> B"`. Otherwise divide by 1024 until the value is below 1000,
  then show one decimal if it is below 100 (`"12.3 GiB"`) or none (`"143 GiB"`), with units `KiB`,
  `MiB`, `GiB`, `TiB`, `PiB`, `EiB`. With `--si`, the same with 1000 and `kB`, `MB`, `GB`, `TB`,
  `PB`, `EB`. Counts use thousands separators (`1,234`).

## 9. Writing frames
- **Color conversion** at write time: 24-bit as `38;2;r;g;b` / `48;2;r;g;b`; 256-color as the
  nearest palette color (D-047): the cube index `16 + 36·R + 6·G + B`, each channel the nearest of
  the levels 0, 95, 135, 175, 215, 255 (boundaries at 48, 115, 155, 195, 235), or for nearly
  neutral colors (channels within 24 of each other) the gray `232 + i` (level `8 + 10i`) when it is
  nearer. No color writes no escape sequences at all, not even bold (D-046), and the box style is
  used (spec 12).
- **Trailing spaces** with no background are not written, so lines end where their content does.
- **Minimal escape sequences:** within a row, an SGR sequence is written only when the style changes;
  a space's foreground is ignored for that comparison.
- **Explorer redraws** keep the previous frame and write only the cells that look different (the
  same grapheme and the same colors at the output depth; a space shows only its background), as
  runs: a cursor move, then the cells. Runs up to 4 cells apart are joined. A run that reaches the
  row's empty end resets the style and erases to the end of the line (`CSI K`), never at the last
  column. Nothing is erased before it is written, and a wide grapheme is always written whole. A
  new terminal size clears the screen and draws everything. The update is one write inside
  synchronized-update markers (`CSI ? 2026 h` / `l`), so terminals that support them never show
  a half-drawn frame (D-072). Without color the explorer writes bold but no colors (D-050).
