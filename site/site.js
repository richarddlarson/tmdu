/*
 * The tmdu website's behavior (spec 19):
 *  1. The terminal demo: plays the frames in demo.js, which tmdu's own renderer drew
 *     (`cargo xtask site`), on a canvas, cell by cell, the way a terminal would.
 *  2. The printed picture beside "Print it, pipe it": one more frame from demo.js.
 *  3. Install: opens the tab for the visitor's system, and copy buttons on every command.
 * The page reads fine without it: the install commands are all in the HTML.
 */
(() => {
  'use strict';
  document.documentElement.classList.add('js');

  const DEMO = window.TMDU_DEMO;
  // The terminal's own colors, for cells that use the default (index -1).
  const TERM_BG = '#0e1116';
  const TERM_FG = '#c9d1d9';
  const MONO =
    'ui-monospace, "SF Mono", "Cascadia Mono", "JetBrains Mono", Menlo, Consolas, "DejaVu Sans Mono", "Liberation Mono", monospace';
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;

  // Line characters: which sides of the cell each one reaches [up, right, down, left].
  const LINES = {
    '─': [0, 1, 0, 1], '│': [1, 0, 1, 0], '┌': [0, 1, 1, 0], '┐': [0, 0, 1, 1],
    '└': [1, 1, 0, 0], '┘': [1, 0, 0, 1], '├': [1, 1, 1, 0], '┤': [1, 0, 1, 1],
    '┬': [0, 1, 1, 1], '┴': [1, 1, 0, 1], '┼': [1, 1, 1, 1],
    '╭': [0, 1, 1, 0], '╮': [0, 0, 1, 1], '╰': [1, 1, 0, 0], '╯': [1, 0, 0, 1],
  };
  // Block characters: the part of the cell they fill [left, top, right, bottom], as fractions.
  const BLOCKS = {
    '█': [0, 0, 1, 1], '▀': [0, 0, 1, 0.5], '▄': [0, 0.5, 1, 1], '▌': [0, 0, 0.5, 1],
    '▐': [0.5, 0, 1, 1], '▏': [0, 0, 1 / 8, 1], '▎': [0, 0, 2 / 8, 1], '▍': [0, 0, 3 / 8, 1],
    '▋': [0, 0, 5 / 8, 1], '▊': [0, 0, 6 / 8, 1], '▉': [0, 0, 7 / 8, 1],
    '▁': [0, 7 / 8, 1, 1], '▂': [0, 6 / 8, 1, 1], '▃': [0, 5 / 8, 1, 1], '▅': [0, 3 / 8, 1, 1],
    '▆': [0, 2 / 8, 1, 1], '▇': [0, 1 / 8, 1, 1],
  };

  /**
   * A canvas drawn as a grid of terminal cells. Cells are twice as tall as wide, like a terminal
   * font's, so the shaded style's half-block pixels come out square. Every edge is rounded to a
   * device pixel, so neighboring cells meet without seams at any zoom.
   */
  class Screen {
    constructor(canvas, cols, rows) {
      this.canvas = canvas;
      this.ctx = canvas.getContext('2d');
      this.cols = cols;
      this.rows = rows;
      this.frame = null;
      this.pointer = null;
      new ResizeObserver(() => this.resize()).observe(canvas.parentElement);
      this.resize();
    }

    resize() {
      const dpr = window.devicePixelRatio || 1;
      const css = this.canvas.parentElement.clientWidth;
      if (!css) return;
      this.cw = (css / this.cols) * dpr;
      this.ch = this.cw * 2;
      this.canvas.style.height = `${(this.ch * this.rows) / dpr}px`;
      this.canvas.width = Math.round(this.cw * this.cols);
      this.canvas.height = Math.round(this.ch * this.rows);
      this.dpr = dpr;
      if (this.frame) this.draw(this.frame, this.pointer);
    }

    x(col) {
      return Math.round(col * this.cw);
    }

    y(row) {
      return Math.round(row * this.ch);
    }

    /** Draws a frame: a list of indexes into DEMO.lines, one per row. */
    draw(frame, pointer = null) {
      this.frame = frame;
      this.pointer = pointer;
      const { ctx } = this;
      const size = Math.min(this.ch * 0.78, this.cw / 0.6);
      const regular = `${size}px ${MONO}`;
      const bold = `bold ${size}px ${MONO}`;
      const t = Math.max(1, Math.round(this.dpr));
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      frame.forEach((line, row) => {
        const y0 = this.y(row);
        const y1 = this.y(row + 1);
        let col = 0;
        for (const [text, fg, bg, flags] of DEMO.lines[line]) {
          const w = flags & 2 ? 2 : 1;
          const fgColor = fg >= 0 ? DEMO.colors[fg] : TERM_FG;
          ctx.font = flags & 1 ? bold : regular;
          for (const c of text) {
            const x0 = this.x(col);
            const x1 = this.x(col + w);
            ctx.fillStyle = bg >= 0 ? DEMO.colors[bg] : TERM_BG;
            ctx.fillRect(x0, y0, x1 - x0, y1 - y0);
            ctx.fillStyle = fgColor;
            const block = BLOCKS[c];
            const lines = LINES[c];
            if (block) {
              const l = x0 + Math.round(block[0] * (x1 - x0));
              const r = x0 + Math.round(block[2] * (x1 - x0));
              const top = y0 + Math.round(block[1] * (y1 - y0));
              const b = y0 + Math.round(block[3] * (y1 - y0));
              ctx.fillRect(l, top, r - l, b - top);
            } else if (lines) {
              const cx = x0 + Math.floor((x1 - x0 - t) / 2);
              const cy = y0 + Math.floor((y1 - y0 - t) / 2);
              if (lines[0]) ctx.fillRect(cx, y0, t, cy - y0 + t);
              if (lines[1]) ctx.fillRect(cx, cy, x1 - cx, t);
              if (lines[2]) ctx.fillRect(cx, cy, t, y1 - cy);
              if (lines[3]) ctx.fillRect(x0, cy, cx - x0 + t, t);
            } else if (c !== ' ') {
              ctx.fillText(c, (x0 + x1) / 2, (y0 + y1) / 2 + t / 2);
            }
            col += w;
          }
        }
      });
      if (pointer) this.drawPointer(pointer);
    }

    /** An arrow pointer whose tip is in the middle of the cell. */
    drawPointer([col, row]) {
      const { ctx } = this;
      const s = this.ch / 16;
      const x = (this.x(col) + this.x(col + 1)) / 2;
      const y = (this.y(row) + this.y(row + 1)) / 2;
      const arrow = [
        [0, 0], [0, 16], [4, 12.5], [7, 19], [9.5, 18], [6.5, 11.5], [12, 11.5],
      ];
      ctx.beginPath();
      arrow.forEach(([ax, ay], i) => (i ? ctx.lineTo : ctx.moveTo).call(ctx, x + ax * s, y + ay * s));
      ctx.closePath();
      ctx.fillStyle = '#ffffff';
      ctx.strokeStyle = '#000000';
      ctx.lineWidth = Math.max(1, s * 1.2);
      ctx.lineJoin = 'round';
      ctx.stroke();
      ctx.fill();
    }
  }

  // ------------------------------------------------------------------ the demo player
  function player(root) {
    const canvas = root.querySelector('canvas');
    const caption = root.querySelector('[data-caption]');
    const keycap = root.querySelector('[data-key]');
    const toggle = root.querySelector('[data-play]');
    const progress = root.querySelector('[data-progress]');
    const screen = new Screen(canvas, DEMO.width, DEMO.height);
    const steps = DEMO.steps;
    // The first frame after the scan: where a still picture starts.
    const firstFull = steps.findIndex((s) => s.caption.startsWith('Every folder'));
    // `?step=N` opens the demo paused at step N (for checking a frame, and for the social image).
    const asked = Number.parseInt(new URLSearchParams(location.search).get('step'), 10);
    const fixed = Number.isInteger(asked) && asked >= 0 && asked < steps.length;
    let index = 0;
    let playing = !reducedMotion && !fixed;
    let visible = true;
    let timer = 0;
    let lastCaption = '';

    progress.innerHTML = steps.map(() => '<i></i>').join('');
    const ticks = [...progress.children];

    function show(i, animateKey) {
      index = (i + steps.length) % steps.length;
      const step = steps[index];
      screen.draw(step.rows, step.pointer);
      if (step.caption) lastCaption = step.caption;
      caption.textContent = step.caption || lastCaption;
      ticks.forEach((t, k) => t.classList.toggle('done', k <= index));
      keycap.classList.remove('show');
      if (step.key && animateKey) {
        keycap.textContent = step.key;
        void keycap.offsetWidth; // restart the animation
        keycap.classList.add('show');
      }
    }

    function schedule() {
      clearTimeout(timer);
      if (!playing || !visible) return;
      const last = index === steps.length - 1;
      timer = setTimeout(() => {
        show(last ? 0 : index + 1, true);
        schedule();
      }, steps[index].hold + (last ? 1200 : 0));
    }

    function setPlaying(on) {
      playing = on;
      toggle.setAttribute('aria-pressed', String(!on));
      toggle.querySelector('span').textContent = on ? 'Pause' : 'Play';
      toggle.dataset.state = on ? 'playing' : 'paused';
      schedule();
    }

    root.querySelector('[data-prev]').addEventListener('click', () => {
      setPlaying(false);
      show(index - 1, true);
    });
    root.querySelector('[data-next]').addEventListener('click', () => {
      setPlaying(false);
      show(index + 1, true);
    });
    toggle.addEventListener('click', () => setPlaying(!playing));
    progress.addEventListener('click', (e) => {
      const k = ticks.indexOf(e.target);
      if (k >= 0) {
        setPlaying(false);
        show(k, true);
      }
    });

    // Rest while the demo is off screen or the tab is hidden.
    new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      schedule();
    }).observe(root);
    document.addEventListener('visibilitychange', () => {
      visible = !document.hidden;
      schedule();
    });

    show(fixed ? asked : playing ? 0 : firstFull, false);
    setPlaying(playing);
  }

  // ------------------------------------------------------------------ install tabs and copying
  function detectSystem() {
    const platform = navigator.userAgentData?.platform || navigator.platform || '';
    const ua = navigator.userAgent;
    if (/Win/i.test(platform) || /Windows/.test(ua)) return 'windows';
    if (/Mac|iPhone|iPad/i.test(platform) || /Mac OS X/.test(ua)) return 'macos';
    if (/Linux|X11|CrOS/i.test(platform) || /Linux|X11/.test(ua)) return 'linux';
    return '';
  }

  function tabs(root, system) {
    const buttons = [...root.querySelectorAll('[role="tab"]')];
    const select = (button, focus) => {
      buttons.forEach((b) => {
        const on = b === button;
        b.setAttribute('aria-selected', String(on));
        b.tabIndex = on ? 0 : -1;
        document.getElementById(b.getAttribute('aria-controls')).hidden = !on;
      });
      if (focus) button.focus();
    };
    buttons.forEach((b, i) => {
      b.addEventListener('click', () => select(b, false));
      b.addEventListener('keydown', (e) => {
        const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
        if (step) select(buttons[(i + step + buttons.length) % buttons.length], true);
      });
    });
    const mine = buttons.find((b) => b.dataset.system === system);
    select(mine || buttons[0], false);
    if (mine) mine.querySelector('.yours').hidden = false;
  }

  function copyButtons() {
    document.querySelectorAll('.cmd').forEach((block) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'copy';
      button.textContent = 'Copy';
      button.setAttribute('aria-label', 'Copy the command');
      button.addEventListener('click', async () => {
        const text = block.querySelector('code').textContent.trim();
        try {
          await navigator.clipboard.writeText(text);
          button.textContent = 'Copied';
        } catch {
          button.textContent = 'Press Ctrl+C';
          getSelection().selectAllChildren(block.querySelector('code'));
        }
        setTimeout(() => (button.textContent = 'Copy'), 1600);
      });
      block.append(button);
    });
  }

  // The hero shows the quickest install for this system.
  function heroCommand(system) {
    const hero = document.querySelector('[data-hero-install]');
    const source = document.querySelector(`[data-quick="${system}"]`);
    if (!hero || !source) return;
    hero.querySelector('code').textContent = source.textContent.trim();
    hero.querySelector('[data-hero-system]').textContent =
      { macos: 'macOS', linux: 'Linux', windows: 'Windows' }[system];
  }

  const system = detectSystem();
  if (DEMO) {
    document.querySelectorAll('[data-demo]').forEach(player);
    const printed = document.querySelector('[data-print] canvas');
    if (printed) new Screen(printed, DEMO.print.width, DEMO.print.height).draw(DEMO.print.rows);
  }
  document.querySelectorAll('[data-tabs]').forEach((root) => tabs(root, system));
  heroCommand(system);
  copyButtons();
})();
