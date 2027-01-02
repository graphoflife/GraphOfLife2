// The small diagrams beside a world: one line for each number, over the steps. And the shape of its network, measured off the page.
import { GROUPS } from './page-atlas.js';
import { tip } from './rules.js';
import { el, number } from './dom.js';

const MOST = 400;
/** The dimension of fewer agents than this says nothing. */
const ROOM = 200;
/** How long the shape rests between two looks, in milliseconds, and how many times as long as a look takes. */
const REST = 700, IDLE = 4;

/** `charts`: key, name, what it means if that is not clear, and whether it is a share. */
export function sparks(charts) {
  let log = false;
  const all = charts.map(([key, label, says, share]) => {
    const b = el('b', {}, '–'), line = el('div', { class: 'line' }), ends = el('i');
    return { key, share, b, line, ends, list: [], box: el('div', { class: 'spark' }, el('span', {}, label, says ? tip(label, () => [el('b', {}, label), el('p', {}, says)]) : '', ends), b, line) };
  });
  const said = (s, v) => s.share ? `${number(v * 100, 1)}%` : number(v, Math.abs(v) < 1 ? 3 : 2);
  function plot(s) {
    if (!s.list.length) { s.line.replaceChildren(); s.b.textContent = '–'; s.ends.textContent = ''; return; }
    const values = s.list.map(p => p[1]), top = Math.max(...values, 1e-9), least = log ? Math.min(...values.filter(v => v > 0), top) : 0, from = s.list[0][0], span = Math.max(1, s.list.at(-1)[0] - from);
    // By doublings the least that is not nothing stands at the bottom.
    const high = v => log ? (v <= 0 ? 0 : top > least ? Math.log(v / least) / Math.log(top / least) : 1) : v / top;
    s.b.textContent = said(s, values.at(-1));
    s.line.innerHTML = `<svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true"><path d="M${s.list.map(p => `${((p[0] - from) / span * 100).toFixed(2)} ${(29 - high(p[1]) * 27).toFixed(2)}`).join('L')}"/></svg>`;
    s.ends.textContent = log ? ` from ${said(s, least)} to ${said(s, top)}` : '';
  }
  return {
    boxes: all.map(s => s.box),
    /** What is missing is left as it was. A text stands in place of a number that cannot be told. */
    add(step, values) {
      for (const s of all) {
        const v = values[s.key];
        if (v === undefined) continue;
        if (typeof v === 'string') { s.b.textContent = v; continue; }
        s.list.push([step, v]);
        if (s.list.length > MOST) s.list = s.list.filter((_, i) => i % 2);
        plot(s);
      }
    },
    clear() { for (const s of all) { s.list = []; plot(s); } },
    scale(on) { log = on; all.forEach(plot); },
  };
}

const SHOWN = [['Shape', 'dimension'], ['Shape', 'dimension_walk'], ['Shape', 'way'], ['Loops', 'core_2', true], ['Loops', 'clustering', true], ['Pieces and links', 'largest', true], ['Pieces and links', 'hub', true]];
/** What is told of a shape. Shares are of the largest piece, as in the Atlas. */
export const told = shape => shape.nodes * shape.largest >= ROOM ? shape : { ...shape, dimension: 'too small', dimension_walk: 'too small' };

/** The shape of the network. A worker of its own measures it, so the world never waits. Large networks are measured more seldom. */
export function shaping() {
  const lines = sparks(SHOWN.map(([group, key, share]) => [key, GROUPS[group][key][0], GROUPS[group][key][2], share]));
  const when = el('span', { class: 'when' });
  let worker = null, last = null, seen = -1, busy = false, turn = 0, rest = 0, timer = null;
  function look() {
    if (busy || !last || last.step === seen || last.n < 2) return;
    const wait = rest - performance.now();
    if (wait > 0) { clearTimeout(timer); timer = setTimeout(look, wait); return; }
    if (!worker) {
      worker = new Worker(new URL('./life-shape-worker.js', import.meta.url), { type: 'module' });
      worker.onmessage = ({ data }) => {
        busy = false; rest = performance.now() + Math.max(REST, data.ms * IDLE);
        if (data.turn === turn) { lines.add(data.step, told(data.shape)); when.textContent = `at step ${data.step.toLocaleString('en-US')}`; }
        look();
      };
      // Without it the world plays on, and these lines stay empty.
      worker.onerror = () => { when.textContent = 'cannot be measured here'; };
    }
    busy = true; seen = last.step;
    worker.postMessage({ n: last.n, links: last.links, step: last.step, turn });
  }
  return {
    box: el('div', { class: 'panel sparks' }, el('div', { class: 'spark-head' }, el('span', {}, 'Shape of the network'), when), lines.boxes),
    /** A new picture of the world. */
    see(d) { last = d; look(); },
    clear() { turn++; last = null; seen = -1; rest = 0; clearTimeout(timer); when.textContent = ''; lines.clear(); },
    scale: lines.scale,
    close() { clearTimeout(timer); last = null; worker?.terminate(); },
  };
}
