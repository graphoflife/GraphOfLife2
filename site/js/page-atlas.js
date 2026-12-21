// Every world played so far, as a map and a table.
import { DIGITS } from './law.js';
import { data, el, number } from './dom.js';

const READINGS = { agents: 'Agents', links_per_agent: 'Links per agent', ratio: 'Clumping, world over twin', order: 'Power of clumping', clustering: 'Clustering', dimension: 'Dimension', distance: 'Typical distance', top_hub: 'Largest hub', gini: 'Inequality', births: 'Births per agent and step', strategies: 'Kinds of mind', kept_changes: 'Changes kept', kinds_2: 'Kinds of neighbourhood' };
const LOG = new Set(['agents', 'ratio', 'distance', 'strategies', 'kinds_2', 'top_hub']);

export async function show(page) {
  const { runs, made } = await data('atlas');
  let likes = new Set();
  try { likes = new Set(JSON.parse(localStorage.getItem('gol2.likes') || '[]')); } catch { /* none */ }
  const state = { x: 'links_per_agent', y: 'ratio', digits: {}, tokens: '', liked: false, sort: 'ratio', down: true };
  const map = el('div', { class: 'panel' }), table = el('div', { class: 'scroll' }), count = el('span', { class: 'note' });
  const choose = (label, options, now, on) => { const s = el('select', { onchange: () => { on(s.value); draw(); } }, options.map(([v, t]) => el('option', { value: v, selected: v === now }, t))); return el('label', {}, label, s); };
  page.append(el('h1', {}, 'Atlas'),
    el('p', { class: 'lead' }, 'Each point is a world that was played. Open one to watch it again: its number is all it takes.'),
    el('div', { class: 'row filters' }, choose('Across', Object.entries(READINGS), state.x, v => { state.x = v; }), choose('Up', Object.entries(READINGS), state.y, v => { state.y = v; }),
      choose('Tokens', [['', 'all'], ...[...new Set(runs.map(r => r.t))].sort((a, b) => a - b).map(t => [String(t), t.toLocaleString('en-US')])], '', v => { state.tokens = v; }),
      el('button', { 'aria-pressed': 'false', onclick: e => { state.liked = !state.liked; e.currentTarget.setAttribute('aria-pressed', String(state.liked)); draw(); } }, 'Favourites')),
    el('details', {}, el('summary', { class: 'note' }, 'Only laws with these digits'), el('div', { class: 'row filters', style: 'margin-top:8px' }, DIGITS.map(([l, q, o], k) => { const c = choose(l, [['', 'any'], ...o.map((t, v) => [String(v), `${v} ${t}`])], '', v => { state.digits[k] = v; }); c.title = q; return c; }))),
    count, map, table, el('p', { class: 'note' }, `Read from the lab on ${made}. Worlds that died or stood still are in the table with their last reading.`));

  const value = (r, k) => r.r[k];
  function draw() {
    const list = runs.filter(r => (!state.tokens || r.t === +state.tokens) && (!state.liked || likes.has(r.a)) && Object.entries(state.digits).every(([k, v]) => !v || r.a[k] === v));
    count.textContent = `${list.length.toLocaleString('en-US')} of ${runs.length.toLocaleString('en-US')} worlds`;
    const spots = list.filter(r => [state.x, state.y].every(k => Number.isFinite(value(r, k)) && (!LOG.has(k) || value(r, k) > 0)));
    map.replaceChildren(el('h2', {}, `${READINGS[state.y]} against ${READINGS[state.x].toLowerCase()}`));
    if (spots.length) {
      const f = k => LOG.has(k) ? Math.log10 : v => v, fx = f(state.x), fy = f(state.y);
      const xs = spots.map(r => fx(value(r, state.x))), ys = spots.map(r => fy(value(r, state.y)));
      const span = v => { const a = Math.min(...v), b = Math.max(...v); return [a, b > a ? b : a + 1]; };
      const [x0, x1] = span(xs), [y0, y1] = span(ys), X = v => 60 + (v - x0) / (x1 - x0) * 900, Y = v => 380 - (v - y0) / (y1 - y0) * 350;
      const tick = (a, b, k) => [0, .25, .5, .75, 1].map(t => { const v = a + (b - a) * t; return [v, number(LOG.has(k) ? 10 ** v : v)]; });
      map.insertAdjacentHTML('beforeend', `<svg class="chart map" viewBox="0 0 980 420" role="img" aria-label="Map of worlds">
        ${tick(y0, y1, state.y).map(([v, t]) => `<line class="grid" x1="60" x2="960" y1="${Y(v)}" y2="${Y(v)}"/><text x="52" y="${Y(v) + 4}" text-anchor="end">${t}</text>`).join('')}
        ${tick(x0, x1, state.x).map(([v, t]) => `<text x="${X(v)}" y="402" text-anchor="middle">${t}</text>`).join('')}
        ${spots.map((r, i) => `<a href="#/world/${r.a}"><title>${r.a}\n${READINGS[state.x]} ${number(value(r, state.x))}\n${READINGS[state.y]} ${number(value(r, state.y))}</title><circle cx="${X(xs[i]).toFixed(1)}" cy="${Y(ys[i]).toFixed(1)}" r="${2.5 + Math.log2(r.t / 1024) * 0.7}" fill="var(${likes.has(r.a) ? '--gold' : r.e === 'asked' ? '--accent' : '--muted-2'})" fill-opacity=".6"/></a>`).join('')}</svg>`);
    } else map.append(el('p', { class: 'note' }, 'No world here has both readings.'));
    const columns = [['a', 'World'], ['e', 'End'], ...['agents', 'links_per_agent', 'ratio', 'order', 'clustering', 'dimension', 'gini'].map(k => [k, READINGS[k]])];
    const key = r => ['a', 'e'].includes(state.sort) ? r[state.sort] : value(r, state.sort) ?? -Infinity;
    const sorted = [...list].sort((p, q) => (key(p) < key(q) ? -1 : key(p) > key(q) ? 1 : 0) * (state.down ? -1 : 1)).slice(0, 100);
    table.replaceChildren(el('table', { class: 'atlas-table' }, el('thead', {}, el('tr', {}, el('th', {}, ''), columns.map(([k, t]) => el('th', {}, el('button', { onclick: () => { state.down = state.sort === k ? !state.down : true; state.sort = k; draw(); } }, t + (state.sort === k ? (state.down ? ' ↓' : ' ↑') : '')))))),
      el('tbody', {}, sorted.map(r => el('tr', {}, el('td', {}, el('button', { class: 'star', 'aria-label': 'Favourite', 'aria-pressed': String(likes.has(r.a)), onclick: () => { likes.has(r.a) ? likes.delete(r.a) : likes.add(r.a); try { localStorage.setItem('gol2.likes', JSON.stringify([...likes])); } catch { /* for the visit */ } draw(); } }, '★')),
        el('td', {}, el('a', { href: `#/world/${r.a}` }, r.a)), el('td', {}, { asked: 'lives', still: `still at ${r.n}`, dead: `dead at ${r.n}` }[r.e] || r.e), columns.slice(2).map(([k]) => el('td', {}, number(value(r, k)))))))));
  }
  draw();
}
