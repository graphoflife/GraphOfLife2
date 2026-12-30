// How many milliseconds each phase of a step takes: areas on top of each other over the steps, and the numbers beside their names.
import { el } from './dom.js';

const MOST = 240, HIGH = 100, WIDE = 300;
const ms = v => v >= 100 ? Math.round(v).toLocaleString('en-US') : v >= 10 ? v.toFixed(1) : v.toFixed(2);
/** The next round number above: 1, 2 or 5 and noughts. */
export const round = v => { const ten = 10 ** Math.floor(Math.log10(v)); return ten * [1, 2, 5, 10].find(k => k * ten >= v * 0.999); };

export function timing(phases) {
  const names = [...phases.map(p => ({ key: p.letter, title: p.title })), { key: 'rest', title: 'Everything else' }];
  let list = [], at = -1;
  const head = el('b', {}, '–'), when = el('span', { class: 'when' }), top = el('span', { class: 'tick' }), from = el('span'), to = el('span'), rows = el('tbody');
  const plot = el('div', { class: 'plot', tabindex: '0', role: 'img', 'aria-label': 'Milliseconds of each phase over the steps. The numbers stand in the table below.' });
  const lines = names.map(n => { const value = el('td', {}, '–'), tr = el('tr', { hidden: true, 'data-phase': n.key }, el('th', { scope: 'row' }, el('i'), n.title), value); return { tr, value }; });
  rows.append(...lines.map(l => l.tr).toReversed());
  const sum = v => v.reduce((a, b) => a + b, 0);

  function numbers() {
    const one = list[at] || list.at(-1);
    if (!one) return;
    head.textContent = ms(sum(one.v));
    when.textContent = at >= 0 ? `at step ${one.step.toLocaleString('en-US')}` : '';
    lines.forEach((l, k) => { l.value.textContent = ms(one.v[k]); });
    plot.querySelector('.cross')?.setAttribute('x', String(place(one.step) - 0.5));
    plot.querySelector('.cross')?.toggleAttribute('hidden', at < 0);
  }
  const place = step => { const a = list[0].step, b = list.at(-1).step; return b > a ? (step - a) / (b - a) * WIDE : 0; };
  function paint() {
    const used = names.map((_, k) => list.some(e => e.v[k] > 0)), most = round(Math.max(1e-3, ...list.map(e => sum(e.v)))), y = v => HIGH - v / most * HIGH;
    lines.forEach((l, k) => { l.tr.hidden = !used[k]; });
    top.textContent = `${most} ms`;
    from.textContent = list[0].step.toLocaleString('en-US'); to.textContent = `step ${list.at(-1).step.toLocaleString('en-US')}`;
    const low = list.map(() => 0);
    const areas = names.map((n, k) => {
      if (!used[k]) return '';
      const under = low.map((v, i) => `${place(list[i].step).toFixed(1)} ${y(v).toFixed(2)}`);
      list.forEach((e, i) => { low[i] += e.v[k]; });
      const over = low.map((v, i) => `${place(list[i].step).toFixed(1)} ${y(v).toFixed(2)}`);
      return `<path data-phase="${n.key}" d="M${over.join('L')}L${under.reverse().join('L')}Z"/>`;
    });
    plot.innerHTML = `<svg viewBox="0 0 ${WIDE} ${HIGH}" preserveAspectRatio="none" aria-hidden="true"><path class="grid" d="M0 .5H${WIDE}M0 ${HIGH / 2}H${WIDE}M0 ${HIGH - 0.5}H${WIDE}"/>${areas.join('')}<rect class="cross" y="0" width="1" height="${HIGH}" hidden/></svg>`;
    numbers();
  }
  const hover = x => { const box = plot.getBoundingClientRect(), goal = (x - box.left) / box.width * WIDE; at = list.length ? list.reduce((best, e, k) => Math.abs(place(e.step) - goal) < Math.abs(place(list[best].step) - goal) ? k : best, 0) : -1; numbers(); };
  const away = () => { at = -1; numbers(); };
  for (const name of ['pointermove', 'pointerdown']) plot.addEventListener(name, e => hover(e.clientX));
  for (const name of ['pointerleave', 'blur']) plot.addEventListener(name, away);
  plot.addEventListener('keydown', e => { const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key]; if (!by || !list.length) return; e.preventDefault(); at = Math.max(0, Math.min(list.length - 1, (at < 0 ? list.length - 1 : at) + by)); numbers(); });
  return {
    box: el('div', { class: 'times' }, el('div', { class: 'title' }, el('span', {}, 'Milliseconds per step ', when), head), el('div', { class: 'frame' }, top, plot), el('div', { class: 'ends' }, from, to), el('table', {}, rows)),
    /** The average of each phase since the last call. Old ones are joined two by two, so that nothing is left out. */
    add(step, v) {
      list.push({ step, v });
      if (list.length > MOST) { list = Array.from({ length: Math.ceil(list.length / 2) }, (_, i) => { const a = list[2 * i], b = list[2 * i + 1] || a; return { step: b.step, v: a.v.map((x, k) => (x + b.v[k]) / 2) }; }); at = -1; }
      paint();
    },
    clear() { list = []; at = -1; plot.replaceChildren(); head.textContent = '–'; when.textContent = top.textContent = from.textContent = to.textContent = ''; for (const l of lines) l.tr.hidden = true; },
  };
}
