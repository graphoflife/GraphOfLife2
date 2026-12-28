// The picture of a world stays in sight: once its place has been scrolled away it becomes a small window, which can be moved and sized.
import { el } from './dom.js';

const KEY = 'gol.afloat', GAP = 8, LEAST = 150, TALL = 0.74;
const between = (x, a, b) => Math.max(a, Math.min(Math.max(a, b), x));
/** Where it floats: `x` and `y` are shares of the free room, so that it stays inside a window of any size. `w` is its width in pixels, or 0 for the usual one. */
const START = { x: 1, y: 0, w: 0 };
const stored = () => { try { const s = JSON.parse(localStorage.getItem(KEY)); return ['x', 'y', 'w'].every(k => Number.isFinite(s?.[k])) ? s : { ...START }; } catch { return { ...START }; } };

/** `stage` is the picture, `under` the bar at the top that it never covers, `extra` are buttons for the small window. */
export function afloat(stage, under, extra = []) {
  let at = stored(), floats = false;
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  const grip = el('button', { type: 'button', class: 'grip', title: 'Drag to move. A double click puts it back to the right', 'aria-label': 'Move the picture: drag it, or use the arrow keys' }, '⠿ move');
  const size = el('button', { type: 'button', class: 'size', title: 'Drag to change the size', 'aria-label': 'Change the size of the picture: drag, or use the arrow keys' });
  const back = el('button', { type: 'button', title: 'Back to the large picture', 'aria-label': 'Back to the large picture', onclick: () => scrollTo({ top: 0, behavior: still.matches ? 'auto' : 'smooth' }) }, '⤢');
  stage.append(el('div', { class: 'hold' }, grip, ...extra, back), size);
  const perch = el('div', { class: 'perch' }, stage);

  const room = () => {
    const top = under.getBoundingClientRect().bottom + GAP, wide = document.documentElement.clientWidth - 2 * GAP, high = innerHeight - top - GAP;
    const most = Math.min(wide, high / TALL), w = between(at.w || Math.min(300, wide * 0.44), LEAST, most);
    return { top, w, h: w * TALL, most, across: Math.max(0, wide - w), down: Math.max(0, high - w * TALL) };
  };
  function place() {
    const box = perch.getBoundingClientRect(), bar = under.getBoundingClientRect().bottom;
    // It floats as soon as only a strip of its own place is left.
    const on = box.height > 0 && box.bottom - bar < Math.min(240, box.height * 0.4);
    if (on !== floats) { floats = on; stage.classList.toggle('afloat', on); }
    if (!on) return;
    const r = room();
    stage.style.setProperty('--x', `${GAP + at.x * r.across}px`);
    stage.style.setProperty('--y', `${r.top + at.y * r.down}px`);
    stage.style.setProperty('--w', `${r.w}px`);
    stage.style.setProperty('--h', `${r.h}px`);
  }
  const keep = () => { try { localStorage.setItem(KEY, JSON.stringify(at)); } catch { /* kept for the visit */ } };
  const move = (dx, dy) => { const r = room(); at = { ...at, x: r.across ? between(at.x + dx / r.across, 0, 1) : at.x, y: r.down ? between(at.y + dy / r.down, 0, 1) : at.y }; place(); };
  /** The corner that is held follows the mouse, and the opposite one stays where it is. */
  const grow = by => {
    const r = room(), left = at.x * r.across, up = at.y * r.down, w = between(r.w + by, LEAST, r.most);
    at = { ...at, w };
    const n = room();
    at.x = n.across ? between((left + r.w - w) / n.across, 0, 1) : 0;
    at.y = n.down ? between(up / n.down, 0, 1) : 0;
    place();
  };
  const held = (button, pulled, step) => {
    let was = null;
    button.addEventListener('pointerdown', e => { if (e.button) return; was = [e.clientX, e.clientY]; button.setPointerCapture(e.pointerId); });
    button.addEventListener('pointermove', e => { if (!was) return; pulled(e.clientX - was[0], e.clientY - was[1]); was = [e.clientX, e.clientY]; });
    for (const end of ['pointerup', 'pointercancel']) button.addEventListener(end, () => { if (was) keep(); was = null; });
    button.addEventListener('keydown', e => { const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]; if (d) { e.preventDefault(); pulled(d[0] * step, d[1] * step); keep(); } });
  };
  held(grip, move, 24);
  held(size, dx => grow(-dx), 24);
  grip.addEventListener('dblclick', () => { at = { ...START }; place(); keep(); });

  addEventListener('scroll', place, { passive: true });
  addEventListener('resize', place);
  const seen = new ResizeObserver(place);
  seen.observe(perch); seen.observe(under);
  return { perch, close: () => { removeEventListener('scroll', place); removeEventListener('resize', place); seen.disconnect(); } };
}
