// A map and a table of many worlds. The Atlas and the archive of the old engine both use it.
import { el, number } from './dom.js';

/** `runs`: a (number), t (tokens), n (steps), e (how it ended), r (readings by name). `groups`: the readings under their headings, each with its name,
 *  whether its axis starts out logarithmic, and what it says. `rules`: questions with their answers; `answer(run, k)` is what a run answers to the k-th.
 *  `experiments`: for what worlds were played, each with its name; `b` of a run is one of them. */

const short = v => v === undefined || v === null ? '–' : v !== 0 && Math.abs(v) < 0.1 ? String(+v.toPrecision(2)) : number(v);

/** Round numbers from a to b; on a log axis a and b are powers of ten. */
function ticks(a, b, log) {
  if (log && b - a >= 1) {
    const by = Math.ceil((b - a) / 6), some = b - a < 2.5 ? [1, 2, 5] : [1], out = [];
    for (let e = Math.floor(a); e <= b; e += by) for (const k of some) { const v = e + Math.log10(k); if (v >= a && v <= b) out.push([v, short(k * 10 ** e)]); }
    return out;
  }
  const [from, to] = log ? [10 ** a, 10 ** b] : [a, b], rough = (to - from) / 5, ten = 10 ** Math.floor(Math.log10(rough));
  const by = ten * [1, 2, 5, 10].find(k => k * ten >= rough), out = [];
  for (let i = Math.ceil(from / by); i * by <= to; i++) { const v = i * by; if (!log || v > 0) out.push([log ? Math.log10(v) : v, short(+v.toPrecision(6))]); }
  return out;
}

export function atlas(page, { title = 'Atlas', lead, runs, groups, columns: COLUMNS, x, y, rules, answer, link, likes: store, foot, experiments = [] }) {
  const GROUPS = groups, READINGS = Object.assign({}, ...Object.values(GROUPS));
  let likes = new Set();
  try { likes = new Set(JSON.parse(localStorage.getItem(store) || '[]')); } catch { /* none */ }
  const state = { x, y, log: {}, rules: {}, tokens: '', steps: '', source: '', liked: false, living: true, sort: y, down: true };
  const map = el('div', { class: 'panel' }), table = el('div', { class: 'scroll' }), count = el('span', { class: 'note' });
  const option = now => ([v, t]) => el('option', { value: v, selected: v === now }, t);
  const choose = (label, options, now, on) => { const s = el('select', { onchange: () => { on(s.value); draw(); } }, options.map(option(now))); return el('label', {}, label, s); };
  const names = k => READINGS[k][0];
  /** One axis: which reading, and whether its steps are times ten or plus ten. */
  function axis(way, label) {
    const log = el('button', { 'aria-pressed': 'false', title: 'Equal steps on this axis multiply instead of add', onclick: () => { set(!state.log[way]); draw(); } }, `Log ${way}`);
    const set = on => { state.log[way] = on; log.setAttribute('aria-pressed', String(on)); };
    const s = el('select', { onchange: () => { state[way] = s.value; set(!!READINGS[s.value][1]); draw(); } },
      Object.entries(GROUPS).map(([g, of]) => el('optgroup', { label: g }, Object.entries(of).map(([k, [t]]) => option(state[way])([k, t])))));
    set(!!READINGS[state[way]][1]);
    return el('span', { class: 'row' }, el('label', {}, label, s), log);
  }
  const each = k => [['', 'all'], ...[...new Set(runs.map(r => r[k]))].sort((a, b) => a - b).map(t => [String(t), t.toLocaleString('en-US')])];
  const common = each('n').filter(([v]) => !v || runs.filter(r => r.e === 'asked' && r.n === +v).length >= 10);
  page.append(el('h1', {}, title),
    el('p', { class: 'lead' }, lead),
    el('div', { class: 'row filters' }, axis('x', 'Across'), axis('y', 'Up'),
      choose('Tokens', each('t'), '', v => { state.tokens = v; }), choose('Steps', common, '', v => { state.steps = v; }),
      experiments.length ? choose('Experiment', [['', 'all'], ...experiments], '', v => { state.source = v; }) : '',
      el('button', { 'aria-pressed': 'true', title: 'Leaves out worlds that died, stood still or got too many links', onclick: e => { state.living = !state.living; e.currentTarget.setAttribute('aria-pressed', String(state.living)); draw(); } }, 'Only living ones'),
      el('button', { 'aria-pressed': 'false', onclick: e => { state.liked = !state.liked; e.currentTarget.setAttribute('aria-pressed', String(state.liked)); draw(); } }, 'Favourites')),
    el('details', {}, el('summary', { class: 'note' }, 'Only worlds with these rules'), el('div', { class: 'row filters', style: 'margin-top:8px' }, rules.map(([q, answers], k) => choose(q, [['', 'any'], ...answers], '', v => { state.rules[k] = v; })))),
    count, map, table, el('p', { class: 'note' }, foot));

  const value = (r, k) => r.r[k];
  function draw() {
    const list = runs.filter(r => (!state.tokens || r.t === +state.tokens) && (!state.steps || r.n === +state.steps) && (!state.source || r.b === state.source) && (!state.liked || likes.has(r.a)) && (!state.living || r.e === 'asked') && Object.entries(state.rules).every(([k, v]) => !v || answer(r, k) === v));
    const read = list.filter(r => [state.x, state.y].every(k => Number.isFinite(value(r, k))));
    const spots = read.filter(r => ['x', 'y'].every(w => !state.log[w] || value(r, state[w]) > 0)), hidden = read.length - spots.length;
    count.textContent = `${list.length.toLocaleString('en-US')} of ${runs.length.toLocaleString('en-US')} worlds, ${spots.length.toLocaleString('en-US')} on the map.${hidden ? ` ${hidden.toLocaleString('en-US')} with a 0 or less have no place on a log axis.` : ''}`;
    map.replaceChildren(el('h2', {}, `${names(state.y)} against ${names(state.x).toLowerCase()}`));
    if (spots.length) {
      const f = w => state.log[w] ? Math.log10 : v => v, fx = f('x'), fy = f('y');
      const xs = spots.map(r => fx(value(r, state.x))), ys = spots.map(r => fy(value(r, state.y)));
      const span = v => { const a = Math.min(...v), b = Math.max(...v), room = (b - a || 1) * 0.02; return [a - room, b + room]; };
      const [x0, x1] = span(xs), [y0, y1] = span(ys), wide = innerWidth < 640 ? 440 : 980, X = v => 60 + (v - x0) / (x1 - x0) * (wide - 80), Y = v => 380 - (v - y0) / (y1 - y0) * 350;
      map.insertAdjacentHTML('beforeend', `<svg class="chart map" viewBox="0 0 ${wide} 420" role="img" aria-label="Map of worlds">
        ${ticks(y0, y1, state.log.y).map(([v, t]) => `<line class="grid" x1="60" x2="${wide - 20}" y1="${Y(v)}" y2="${Y(v)}"/><text x="52" y="${Y(v) + 4}" text-anchor="end">${t}</text>`).join('')}
        ${ticks(x0, x1, state.log.x).map(([v, t]) => `<line class="grid" x1="${X(v)}" x2="${X(v)}" y1="30" y2="380"/><text x="${X(v)}" y="402" text-anchor="middle">${t}</text>`).join('')}
        ${spots.map((r, i) => `<a href="${link(r.a)}"><title>${r.a}, step ${r.n}${r.b ? `, experiment ${r.b === 'U' ? 'U17' : r.b}` : ''}\n${names(state.x)} ${short(value(r, state.x))}\n${names(state.y)} ${short(value(r, state.y))}</title><circle cx="${X(xs[i]).toFixed(1)}" cy="${Y(ys[i]).toFixed(1)}" r="${2.5 + Math.log2(r.t / 1024) * 0.7}" fill="var(${likes.has(r.a) ? '--gold' : r.e === 'asked' ? '--accent' : '--muted-2'})" fill-opacity=".6"/></a>`).join('')}</svg>`);
    } else map.append(el('p', { class: 'note' }, 'No world here has both readings.'));
    for (const k of new Set([state.y, state.x])) map.append(el('p', { class: 'note' }, el('b', {}, `${names(k)}. `), READINGS[k][2]));
    const columns = [['a', 'World'], ['e', 'End'], ...[...new Set([state.x, state.y, ...COLUMNS])].map(k => [k, names(k)])];
    if (!columns.some(([k]) => k === state.sort)) state.sort = state.y;
    const key = r => ['a', 'e'].includes(state.sort) ? r[state.sort] : value(r, state.sort) ?? -Infinity;
    const sorted = [...list].sort((p, q) => (key(p) < key(q) ? -1 : key(p) > key(q) ? 1 : 0) * (state.down ? -1 : 1)).slice(0, 100);
    table.replaceChildren(el('table', { class: 'atlas-table' }, el('thead', {}, el('tr', {}, el('th', {}, ''), columns.map(([k, t]) => el('th', {}, el('button', { onclick: () => { state.down = state.sort === k ? !state.down : true; state.sort = k; draw(); } }, t + (state.sort === k ? (state.down ? ' ↓' : ' ↑') : '')))))),
      el('tbody', {}, sorted.map(r => el('tr', {}, el('td', {}, el('button', { class: 'star', 'aria-label': 'Favourite', 'aria-pressed': String(likes.has(r.a)), onclick: () => { likes.has(r.a) ? likes.delete(r.a) : likes.add(r.a); try { localStorage.setItem(store, JSON.stringify([...likes])); } catch { /* for the visit */ } draw(); } }, '★')),
        el('td', {}, el('a', { href: link(r.a) }, r.a)), el('td', {}, { asked: 'lives', still: `still at ${r.n}`, dead: `dead at ${r.n}`, 'too many links': `too many links at ${r.n}` }[r.e] || r.e), columns.slice(2).map(([k]) => el('td', {}, short(value(r, k)))))))));
  }
  draw();
}
