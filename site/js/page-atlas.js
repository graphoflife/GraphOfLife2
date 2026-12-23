// Every world played so far, as a map and a table.
import { DIGITS } from './law.js';
import { data, el, number } from './dom.js';

// Each reading: its name, whether its axis starts out logarithmic, and what it says.
const GROUPS = {
  Size: {
    tokens: ['Tokens', 1, 'How many tokens the world has. They never change in number.'],
    steps: ['Steps played', 1, 'After how many steps the world was read.'],
    agents: ['Agents', 1, 'How many agents live at the end.'],
    agents_per_token: ['Agents per token', 0, 'Near 1: almost every agent holds a single token. Near 0: a few agents hold many.'],
    links: ['Links', 1, 'How many links there are at the end.'],
  },
  'Links and loops': {
    links_per_agent: ['Links per agent', 1, 'All links, shared out over all agents. A tree has just under 1.'],
    top_hub: ['Largest hub', 1, 'The most links one agent has, as a share of all agents. 1: it is linked with everyone.'],
    degree_tail: ['How rare hubs are', 0, 'How fast the number of agents falls with the number of their links, among the tenth with the most. Near 2 to 3: a few very large hubs. High: no large hubs.'],
    degree_spread: ['Spread of links', 1, 'How unequal agents are in their number of links. About 1 when links are handed out by chance, more when there are hubs.'],
    loops_per_agent: ['Loops per agent', 1, 'How many links are more than a tree would need, for each agent. 0: a tree, without any loop.'],
    in_core: ['Agents in loops', 0, 'The share of agents that are in a loop or between two loops. The others hang on branches.'],
    clustering: ['Clustering', 0, 'How often two neighbours of the same agent are neighbours too.'],
    agent_cut: ['Weakest agent', 0, 'The largest share of agents that is cut off when one single agent goes. Read only since 23 December 2026.'],
    link_cut: ['Weakest link', 0, 'The largest share of agents that is cut off when one single link goes. Read only since 23 December 2026.'],
  },
  'Shape and order': {
    distance: ['Typical distance', 1, 'How many links lie between two agents, on average.'],
    width: ['Width', 1, 'The longest way found from some agents drawn by chance.'],
    dimension: ['Dimension', 0, 'How the room around an agent grows with the distance: 1 for a line, 2 for a plane. Small worlds have no true dimension and read high.'],
    ratio: ['Clumping, world over twin', 1, 'How much links gather in some places and leave others, against a twin with the same number of links for everyone and otherwise chance. 1: no more than chance.'],
    order: ['Power of clumping', 0, 'Whether clumping still grows as one looks at larger and larger surroundings. 0 or less: order ends somewhere.'],
    centres_64: ['Centres', 1, 'How many places are richer in links than all their surroundings, seen from 64 steps by chance. One great core has a single one. Read only since 21 December 2026.'],
    levels: ['Levels', 0, 'How often agents can be joined into groups, and groups into larger groups, before too few are left.'],
    kinds_2: ['Kinds of neighbourhood', 1, 'How many different surroundings of two steps there are.'],
    shared: ['Order over all sizes', 0, 'How much one half of a region tells about its other half, added up over all sizes of region.'],
  },
  Life: {
    births: ['Births', 1, 'For each agent and step.'],
    conquests: ['Places won', 1, 'How often another mind moves in, for each agent and step. Only in laws where places are contested.'],
    links_made: ['Links made', 1, 'For each agent and step.'],
    links_cut: ['Links lost', 1, 'For each agent and step.'],
    moved: ['Tokens that change hands', 1, 'The share of all tokens in a step.'],
    culled: ['Tokens of dropped pieces', 1, 'The share of all tokens in a step that was in pieces cut off from the largest one. Only in laws where the largest piece lives on.'],
    median_age: ['Age of agents', 1, 'In steps. Half of the agents are older.'],
    gini: ['Inequality', 0, 'The Gini index of the tokens. 0: all have the same. 1: one has everything.'],
    richest: ['Share of the richest', 1, 'The share of all tokens that the richest agent holds.'],
    life_kinds: ['Kinds of lives', 1, 'Agents lead the same kind of life when their tokens, links and age are about the same: within the same doubling. Counted as if all kinds were equally common. Read only since 23 December 2026.'],
    wealth_kinds: ['Kinds of wealth', 0, 'As kinds of lives, by tokens alone. Read only since 23 December 2026.'],
    links_kinds: ['Kinds of links', 0, 'As kinds of lives, by the number of links alone. Read only since 23 December 2026.'],
    trade_rarer: ['The rarer trade', 0, 'The share of agents with the rarer of two trades. At most 0.5. Only in worlds with two trades.'],
    trade_mixed: ['Links between trades', 1, 'How many links join the two trades, over what blind mixing would give. Over 1: they seek each other. Under 1: each trade keeps to itself.'],
    age_kinds: ['Kinds of age', 0, 'As kinds of lives, by age alone. Read only since 23 December 2026.'],
  },
  Minds: {
    strategies: ['Kinds of mind', 1, 'How many minds give different answers.'],
    strategy_bits: ['Variety of minds', 0, 'In bits. 1 more means twice as many kinds that are equally common.'],
    kept_changes: ['Changes kept', 1, 'Changes in answers that are used, over changes in answers that never are. Under 1: selection throws changes out. Over 1: it takes them up.'],
    median_mind_age: ['Age of minds', 1, 'For how many steps an agent has had its mind. Half have had it longer.'],
  },
};
const READINGS = Object.assign({}, ...Object.values(GROUPS));
const COLUMNS = ['agents', 'links_per_agent', 'ratio', 'order', 'clustering', 'dimension', 'gini'];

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

export async function show(page) {
  const { runs: rows, readings, made } = await data('atlas');
  const runs = rows.map(([a, t, e, n, ...r]) => ({ a, t, e, n, r: { tokens: t, steps: n, ...Object.fromEntries(readings.map((k, i) => [k, r[i]])) } }));
  let likes = new Set();
  try { likes = new Set(JSON.parse(localStorage.getItem('gol2.likes') || '[]')); } catch { /* none */ }
  const state = { x: 'links_per_agent', y: 'ratio', log: {}, digits: {}, tokens: '', steps: '', liked: false, sort: 'ratio', down: true };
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
  page.append(el('h1', {}, 'Atlas'),
    el('p', { class: 'lead' }, 'Each point is a world that was played. Open one to watch it again: its number is all it takes.'),
    el('div', { class: 'row filters' }, axis('x', 'Across'), axis('y', 'Up'),
      choose('Tokens', each('t'), '', v => { state.tokens = v; }), choose('Steps', common, '', v => { state.steps = v; }),
      el('button', { 'aria-pressed': 'false', onclick: e => { state.liked = !state.liked; e.currentTarget.setAttribute('aria-pressed', String(state.liked)); draw(); } }, 'Favourites')),
    el('details', {}, el('summary', { class: 'note' }, 'Only laws with these digits'), el('div', { class: 'row filters', style: 'margin-top:8px' }, DIGITS.map(([l, q, o], k) => { const c = choose(l, [['', 'any'], ...o.map((t, v) => [String(v), `${v} ${t}`])], '', v => { state.digits[k] = v; }); c.title = q; return c; }))),
    count, map, table, el('p', { class: 'note' }, `Read from the lab on ${made}. Worlds that died or stood still are in the table with their last reading.`));

  const value = (r, k) => r.r[k];
  function draw() {
    const list = runs.filter(r => (!state.tokens || r.t === +state.tokens) && (!state.steps || r.n === +state.steps) && (!state.liked || likes.has(r.a)) && Object.entries(state.digits).every(([k, v]) => !v || r.a[k] === v));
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
        ${spots.map((r, i) => `<a href="#/world/${r.a}"><title>${r.a}, step ${r.n}\n${names(state.x)} ${short(value(r, state.x))}\n${names(state.y)} ${short(value(r, state.y))}</title><circle cx="${X(xs[i]).toFixed(1)}" cy="${Y(ys[i]).toFixed(1)}" r="${2.5 + Math.log2(r.t / 1024) * 0.7}" fill="var(${likes.has(r.a) ? '--gold' : r.e === 'asked' ? '--accent' : '--muted-2'})" fill-opacity=".6"/></a>`).join('')}</svg>`);
    } else map.append(el('p', { class: 'note' }, 'No world here has both readings.'));
    for (const k of new Set([state.y, state.x])) map.append(el('p', { class: 'note' }, el('b', {}, `${names(k)}. `), READINGS[k][2]));
    const columns = [['a', 'World'], ['e', 'End'], ...[...new Set([state.x, state.y, ...COLUMNS])].map(k => [k, names(k)])];
    if (!columns.some(([k]) => k === state.sort)) state.sort = state.y;
    const key = r => ['a', 'e'].includes(state.sort) ? r[state.sort] : value(r, state.sort) ?? -Infinity;
    const sorted = [...list].sort((p, q) => (key(p) < key(q) ? -1 : key(p) > key(q) ? 1 : 0) * (state.down ? -1 : 1)).slice(0, 100);
    table.replaceChildren(el('table', { class: 'atlas-table' }, el('thead', {}, el('tr', {}, el('th', {}, ''), columns.map(([k, t]) => el('th', {}, el('button', { onclick: () => { state.down = state.sort === k ? !state.down : true; state.sort = k; draw(); } }, t + (state.sort === k ? (state.down ? ' ↓' : ' ↑') : '')))))),
      el('tbody', {}, sorted.map(r => el('tr', {}, el('td', {}, el('button', { class: 'star', 'aria-label': 'Favourite', 'aria-pressed': String(likes.has(r.a)), onclick: () => { likes.has(r.a) ? likes.delete(r.a) : likes.add(r.a); try { localStorage.setItem('gol2.likes', JSON.stringify([...likes])); } catch { /* for the visit */ } draw(); } }, '★')),
        el('td', {}, el('a', { href: `#/world/${r.a}` }, r.a)), el('td', {}, { asked: 'lives', still: `still at ${r.n}`, dead: `dead at ${r.n}` }[r.e] || r.e), columns.slice(2).map(([k]) => el('td', {}, short(value(r, k)))))))));
  }
  draw();
}
