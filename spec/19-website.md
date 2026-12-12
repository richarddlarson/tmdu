# 19 — Website

tmdu's homepage, where people land from a search, a link, or the repository (R-035, D-077). It says
what tmdu is in one sentence, shows it working, and gets it installed. It is written for people who
live in the terminal: quiet, dark, and to the point, with real commands as the calls to action.

## 1. Where it lives
- **Source:** `site/`: `index.html`, `site.css`, `site.js`, `demo.js` (generated, §3), and `img/`
  (`icon.svg`, `social.png`, and the README's pictures `explorer-*.png`). `site/capture.html` lays
  out the generated pictures (§3) and is not deployed. The crate leaves `site/` out.
- **Build:** none beyond copying. The Pages workflow (§5) copies `site/` and writes the latest
  release's version and date into `index.html` in place of `{{version}}` and `{{date}}`.
- **Hosting:** GitHub Pages for this repository, deployed by GitHub Actions:
  `https://richarddlarson.github.io/tmdu/`. The owner's domain **tmdu.dev** (and `www.tmdu.dev`)
  redirects there with a 301, through a redirect service the owner runs outside the repository;
  the repository sets no custom domain for Pages. Links to the site use `https://tmdu.dev`: the
  repository's About box, `Cargo.toml`'s `homepage` (crates.io), and the README. The page's own
  canonical and social-preview addresses stay on `github.io`, where it is served.
- **No dependencies:** plain HTML, CSS, and JavaScript; no framework, no web fonts, no analytics,
  no third-party requests. The page talks to nothing but its own files.

## 2. Look
- Dark only (`color-scheme: dark`), near-black background, thin borders, and generous space.
- The system's sans-serif for prose and its monospace for anything typed; no web fonts.
- The only color is the treemap's palette (spec 10, `src/render/palette.rs`): small cushion-lit
  swatches beside the feature titles, the progress dots, and the speed bar. Links are a soft blue.
- The icon (`img/icon.svg`) is four cushion-shaded treemap tiles in blue, red, green, and yellow.
- Terminal windows are drawn as a plain title bar over the screen; commands sit in dark boxes with a
  `$` prompt that is not copied and a **Copy** button.
- One column under 640 pixels wide, no sideways scrolling; honors reduced motion (§3).

## 3. The terminal demo
The page's picture is tmdu itself: a recording of the explorer, played on a canvas cell by cell.
- **Drawn by tmdu's renderer.** `cargo xtask site` (`xtask/src/site.rs`) builds the snapshot tests'
  synthetic home folder (`tests/common`, spec 18 §5), drives the explorer's `State` with a script of
  keys and one pointer move, composes each screen at 100 × 30 (the smoke test's size, where every
  key hint fits, D-075) with `view::compose`, and writes the frames to `site/demo.js`. One printed
  picture (`tmdu -p -s boxes --box-depth 2`, from `print::compose`) goes in the same file. Nothing
  is scanned and nothing is drawn by hand.
- **The script:** the scan filling in (four partial trees), the finished map, `↓` (selection dims the
  rest), `⏎` into Photos, `↓`, `⌫` back, the pointer over a tile, `c` (by extension), `s` (boxes),
  `+`, `c`, `s`, `v` three times, and `?`. Each step has a caption and a time on screen.
- **Format:** `window.TMDU_DEMO` with the size, the steps (key, caption, time, pointer, and a list of
  row indexes), the printed picture, a color table, and a table of rows shared by all frames (most
  rows repeat between frames). Each row is a list of runs `[text, fg, bg, flags]`: a color is an
  index or -1 for the terminal's default; flags are 1 for bold and 2 for wide graphemes. About
  390 KB, 73 KB compressed.
- **Kept current:** a test in `xtask` (`the_website_demo_is_current`) fails when `site/demo.js`
  differs from what the renderer draws now, so a change to how tmdu looks comes with a new demo.
  Paths are shown with `/` on every OS, as in the snapshots.
- **The player** (`site.js`): cells are twice as tall as wide, and every edge is rounded to a device
  pixel, so half-block pixels are square and neighboring cells meet without seams at any width and
  zoom. Block characters (`▀ █ ▏`…) are drawn as rectangles and line characters (`─ │ ┼`…) as lines,
  not with the font, so they join; other characters use the system monospace, one per cell. The
  pointer is drawn as an arrow. The key that led to a step appears as a key cap that fades. Controls:
  previous, play/pause, next, and one dot per step. It pauses off screen and in a hidden tab, and
  loops with a pause at the end.
- **Reduced motion:** the demo starts paused on the finished map and moves only when asked.
- `?step=N` opens the demo paused at step N (for checking a frame and making the social image).
- **Pictures from the demo**, made again when the look changes:
  - the social image (`img/social.png`, 1200 × 630): `site/capture.html?step=4` captured at that
    size, for example with `firefox --headless --window-size=1200,630 --screenshot`;
  - the README's pictures (`img/explorer-shaded.png`, `-extensions.png`, `-boxes.png`: steps 4, 10,
    and 12): `site/capture.html?step=N&window`, the terminal window alone, captured 1000 pixels wide
    and taller than needed, then trimmed to the window (`convert … -fuzz 1% -trim`) and compressed
    with `optipng`.
  The README's plain-text picture is the print snapshot `boxes_plain_80x24` (spec 18 §5).

## 4. Content, top to bottom
1. **Top bar:** the icon and `tmdu`; Features, Speed, Keys, Install, and GitHub.
2. **Hero:** the version (linked to the release), "beta", "MIT", the three systems; "See what's
   eating your disk."; one sentence on what tmdu is; the quickest install command for the visitor's
   system (§6) with a link to every way; then the demo, with the note that tmdu's own renderer drew
   it from a sample home folder.
3. **Features:** six short panels (two styles, the explorer, native fast paths, accuracy, read-only
   and offline, the same on every system), then **Print it, pipe it, parse it**: print mode and
   JSON, a `jq` example, and the printed picture.
4. **Speed:** "A million files in under a second", from spec 13's measurements only (the shipped
   musl build on Linux: 0.75 s against `du -s` 3.21 s on `realistic-1m`), with how it was measured
   and a link to spec 13. New claims need a measurement there first.
5. **Keys:** the explorer's keys and the mouse (as in the README), with `y` and `o` marked beta
   (D-076, D-079),
   and five example commands.
6. **Install:** the release's version and date, then tabs for macOS, Linux, Windows, and building
   from source, with every route of spec 16 §2: Homebrew, the install scripts, the `.deb` and `.rpm`
   by URL, Scoop, and `cargo install`; winget as coming until it is published. Then direct links to
   the five archives and the install scripts' promises (checksum, no `sudo`).
7. **Built in the open / Releases you can check / It's a beta:** spec-first development, checksums,
   SBOM, and attestations, and where to report problems (the beta panel names no version, so it
   stays true after each release); copying is beta, and on Linux the path
   pastes with Ctrl+V (Ctrl+Shift+V in a terminal), not middle-click or Shift+Insert (D-078).
8. **Footer:** source, changelog, contributing, license, and the credit for cushion treemaps (van
   Wijk and van de Wetering, 1999) and WinDirStat, with "not affiliated".

## 5. Deploying
`.github/workflows/pages.yml`:
- **Triggers:** a release published (so the version follows each release), pushes to `main` that
  change `site/` or the workflow, pull requests that change them (build only, no deploy), and by
  hand.
- **Build:** checkout; `gh release view` gives the latest full release's tag and date (drafts and
  pre-releases never count); copy `site/` to `_site/` without `capture.html`; replace `{{version}}`
  and `{{date}}`; fail if any `{{` is left; upload with `actions/upload-pages-artifact`.
- **Deploy:** `actions/deploy-pages` in the `github-pages` environment, with `pages: write` and
  `id-token: write` in that job only.
- **Repository settings (once, before the first deploy):** Pages source **GitHub Actions**; the
  `github-pages` environment allows `main` and tags `v*` (a run started by publishing a release
  runs on its tag).
- **One deployment per commit:** GitHub Pages keeps the first deployment of a commit and skips a
  second one while reporting success. A release tags a version-bump commit whose push to `main`
  doesn't change `site/`, so the release's deploy is that commit's first. If a release ever tags a
  commit that already deployed the site, push a new commit to `main` (or run the workflow by hand
  from one) to update the version.

## 6. Install suggestions
The hero shows the quickest install for the visitor's system, from `navigator.userAgentData` or the
user agent: Homebrew on macOS, the install script on Linux, and the PowerShell script on Windows
(it needs nothing installed first). Anything else keeps the install script with "Linux and macOS".
The Install tabs open on the same system, marked "yours". Without JavaScript, the hero shows the
install script, the tabs are left out, and every system's commands show one after another under its
name.

## 7. Updating the site
- A change to how tmdu looks: run `cargo xtask site` and commit `site/demo.js` (the test asks for
  it); remake the pictures (§3) whose frames changed, and the README's plain-text picture if that
  snapshot changed.
- New features, keys, or install routes: edit `site/index.html` alongside the README.
- Check the page locally: copy `site/` somewhere, replace `{{version}}` and `{{date}}`, and open
  `index.html` (it works from a file, no server needed).
