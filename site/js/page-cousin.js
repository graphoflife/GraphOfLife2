// A world beside its cousin: the graph of 3DWorldGen whose shape is most like it. The search is engine/src/cousin.rs, and cousin-worker.js runs it.
import { GrownView, settle, LARGEST } from './grown-view.js';
import { helper } from './asking.js';
import { handed } from './cousin-hand.js';
import { isOld } from './page-life.js';
import { views, seg } from './views.js';
import { tip, meaning } from './rules.js';
import { WORDS, MARKS, ends, said, verdict } from './shape-words.js';
import { el, number } from './dom.js';

const STEP = 1000;
/** Worlds to begin with, by their names in the engine: which one, at which step, and what is special there. */
export const EXAMPLES = [
  ['grown;tokens=4096', 1000, 'Grown from three founders'],
  ['chain', 500, 'A ring of thick places'],
  ['arms', 500, 'Rich ones in the middle, with arms'],
  ['river', 500, 'A river'],
  ['start', 1000, 'Places', 'It has fallen into many small pieces.'],
];
const COLOURS = { links: 'Links', loops: 'Loops', groups: 'Neighbourhoods', pieces: 'Pieces' };
const ENDS = { links: ['fewest links', 'the most'], loops: ['in no loop', 'in many'] };
const MEANS = {
  links: 'How many neighbours a node has. The same colour means as many in both pictures.',
  loops: 'A link’s colour says in how many loops of three or four links it is, beside the other links of its own network. The first colour means it is in no loop at all, so cutting it would split the network.',
  groups: 'Nodes with the same colour are more linked with each other than with the rest. The two pictures choose their colours each for itself.',
  pieces: 'Nodes of the same colour hang together. The largest piece has the first colour, and nodes without a link are pale.',
};
/** For at least so long a cousin stays in the picture before a better one takes its place (milliseconds). */
const LOOK = 2500;
/** For about so long the search goes on before it tells how far it is. */
const SLICE = 80;
/** The verdict once more, in the picture. */
const SHORT = { good: 'a good one', distant: 'a distant one', chance: 'chance is as near', none: 'not much alike' };
const whole = n => n.toLocaleString('en-US');
const reading = v => v === null || v === undefined ? '–' : v.toFixed(3);
const wide = s => s < 60 ? `${Math.floor(s)} s` : `${Math.floor(s / 60)} min ${Math.floor(s % 60)} s`;

/** How the distance fell, from round to round. The marks say how near it could come, and what chance reaches. */
export function fall(steps, { round, best, distance, seeds, random, twin }) {
  const W = 300, H = 170, left = 34, right = W - 6, top = 10, low = H - 26, chance = Math.min(random ?? Infinity, twin ?? Infinity);
  if (!best || !Number.isFinite(chance)) return '';
  const most = 1.12 * Math.max(chance, Math.min(2 * chance, steps[0][1])), y = v => low - (low - top) * Math.min(1, v / most);
  // Most happens early, so ten rounds, a hundred and a thousand stand equally far from each other.
  const last = Math.max(10, round), x = r => left + (right - left) * Math.log10(Math.max(1, r)) / Math.log10(last);
  let path = `M${x(steps[0][0]).toFixed(1)} ${y(steps[0][1]).toFixed(1)}`;
  for (const [r, d] of steps.slice(1)) path += `H${x(r).toFixed(1)}V${y(d).toFixed(1)}`;
  const mark = (v, name, words) => `<line class="${name}" x1="${left}" x2="${right}" y1="${y(v).toFixed(1)}" y2="${y(v).toFixed(1)}"/><text class="${name}" x="${left + 4}" y="${(y(v) - 4).toFixed(1)}">${words}</text>`;
  const tens = [1, 10, 100, 1000, 10000, 100000].filter(r => r <= last);
  return `<svg class="chart" viewBox="0 0 ${W} ${H}" role="img" aria-label="The distance fell to ${reading(distance)} after ${round} rounds. Chance is at ${reading(chance)}, two seeds of the cousin are at ${reading(seeds)}.">
    <path class="axis" d="M${left} ${top}V${low}H${right}"/><text x="${left - 5}" y="${low + 4}" text-anchor="end">0</text><text x="${left - 5}" y="${(y(chance) + 4).toFixed(1)}" text-anchor="end">${chance.toFixed(2)}</text>
    ${tens.map(r => `<text x="${x(r).toFixed(1)}" y="${low + 15}" text-anchor="${r === 1 ? 'start' : x(r) > right - 14 ? 'end' : 'middle'}">${whole(r)}</text>`).join('')}
    ${mark(chance, 'chance', 'a network of chance')}${mark(seeds, 'seeds', 'two seeds of the cousin')}
    <path class="fell" d="${path}H${right}"/></svg>`;
}

/** How many nodes have about 1, 2, 4 ... links, as small bars. */
const bars = shape => { const v = MARKS.map(m => shape[`spread_${m}`]), last = v.findLastIndex(x => x > 0.0005) + 1, top = Math.max(...v); return el('span', { class: 'spread', title: MARKS.slice(0, last).map((m, k) => `about ${m}: ${number(v[k] * 100, 1)}%`).join(', ') }, v.slice(0, Math.max(6, last)).map(x => el('i', { style: `height:${Math.max(4, x / top * 100)}%` }))); };

function comparing(names, parts, { target, cousin, table }) {
  const all = Object.values(parts).reduce((a, b) => a + b, 0), says = Object.fromEntries(table.map(t => [t.name, t.says]));
  return el('table', {}, el('thead', {}, el('tr', {}, ['', 'World', 'Cousin', 'Of the distance'].map(t => el('th', {}, t)))), el('tbody', {}, names.map(k => {
    const share = all ? parts[k] / all : 0;
    return el('tr', {}, el('th', { scope: 'row' }, WORDS[k][0], ' ', tip(WORDS[k][0], () => meaning(WORDS[k][0], says[k].replace(/ \(`.*?\)/, '').replaceAll('`', '')))),
      ...[target, cousin].map(s => el('td', {}, k === 'spread' ? bars(s) : said(k, s))),
      el('td', { class: 'share' }, el('i', { style: `width:${(share * 100).toFixed(1)}%` }), `${number(share * 100, 0)}%`));
  })));
}

/** The rules of the cousin in words: the large questions, and whatever is unusual. */
export function rulesOf(told, table) {
  return table.filter(s => !told[s.name][3] && s.group !== 'Size' && (['points', 'links', 'pieces', 'mean', 'closest', 'fewest', 'most'].includes(s.name) || told[s.name][1]))
    .map(s => [s.label, s.words.length ? s.words.find(w => w[0] === told[s.name][0])[1] : told[s.name][0]]);
}

export function show(page, [given, at]) {
  const field = el('input', { value: given || '', 'aria-label': 'The number of a world', placeholder: 'The number of a world', spellcheck: 'false', autocomplete: 'off' });
  const until = el('input', { type: 'number', min: '1', max: '1000000', step: '1', value: String(/^\d+$/.test(at) ? +at : STEP), 'aria-label': 'At which step' });
  const wrong = el('p', { class: 'wrong', role: 'alert' });
  const goto = (world, step) => { location.hash = `#/cousin/${world}/${step}`; };
  page.append(
    el('div', { class: 'head' }, el('h1', {}, '3DWorldGen cousin')),
    el('p', { class: 'lead' }, 'A world grows its network by rules. 3DWorldGen makes graphs in another way: it puts points into a box and links those that are near. The cousin of a world is the graph of 3DWorldGen whose shape is most like it.'),
    el('div', { class: 'top' }, el('form', { class: 'address', onsubmit: e => { e.preventDefault(); if (field.value.trim() && until.checkValidity()) goto(field.value.trim(), +until.value); } },
      field, el('label', { class: 'step-field' }, 'at step', until), el('button', { class: 'main' }, 'Find its cousin')), wrong));
  if (!given) {
    page.append(el('h2', {}, 'Worlds to begin with'), el('ul', { class: 'examples' }, EXAMPLES.map(([name, step, title, about]) => el('li', {}, el('a', { class: 'panel', href: `#/cousin/${name}/${step}` }, el('b', {}, title), about && el('span', {}, about), el('span', { class: 'note' }, `at step ${whole(step)}`))))),
      el('p', { class: 'note' }, 'Or open any world on the page ', el('a', { href: '#/world' }, 'World'), ' and press “Find its 3DWorldGen cousin”. It takes the network as it stands then.'));
    return () => {};
  }
  if (isOld(given)) {
    wrong.replaceChildren('This number is from the old engine. This page plays worlds of the new one. ', el('a', { href: '#/cousin' }, 'Choose another world'));
    return () => {};
  }

  // ---- the two pictures
  let closed = false, frame = 0, turning = false, zoom = 1, running = false, address = '', state = null, compared = null, table = null;
  const failed = e => { wrong.textContent = `The engine could not start: ${e.message || 'this browser cannot run it'}`; };
  const searcher = helper('./cousin-worker.js', failed), grower = helper('./grow-worker.js', failed);
  const sides = ['The world', 'Its best cousin so far'].map((name, k) => {
    const canvas = el('canvas', { 'aria-label': k ? 'The network of the cousin' : 'The network of the world' }), count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' }), stirs = el('span');
    const s = { canvas, count, told, stirs, next: null, busy: false, since: -Infinity, layer: helper('./cousin-worker.js', failed), box: el('div', { class: 'view' }, canvas, count, el('div', { class: 'named' }, name, stirs), told) };
    s.view = new GrownView(canvas, async colour => {
      const g = s.view.last, { rings, groups, wrong: why } = await s.layer.ask('colour', [colour, g.n, g.links]);
      if (why) wrong.textContent = why; else if (s.view.last === g) { s.view.take({ rings, groups }); view.explain(); }
    }, true);
    s.view.graph.steer(i => { if (!s.view.last) return; const at = s.view.pick(i); told.textContent = at < 0 ? '' : `${whole(s.view.last.spots[at * 5 + 3])} link${s.view.last.spots[at * 5 + 3] === 1 ? '' : 's'}`; });
    return s;
  });
  const [left, right] = sides, stage = el('div', { class: 'stage both' }, left.box, right.box);
  // Turning one picture turns the other: both cameras hold the same two angles.
  right.view.graph.turn = left.view.graph.turn;

  /** Both pictures use one scale of colours, from the fewest links in any of the two networks to the most. */
  function scale(mine, g) {
    const all = sides.map(s => s === mine ? g : s.view.last).filter(Boolean).map(g => g.range), now = [Math.min(...all.map(r => r[0])), Math.max(...all.map(r => r[1]))];
    for (const s of sides) {
      const other = s.view.ends?.join() !== now.join();
      s.view.ends = now;
      if (other && s !== mine && s.view.last && s.view.colour === 'links') s.view.paint();
    }
  }
  /** Lays a network out from its links alone, in the same way on both sides. Of several that wait only the newest is taken. */
  async function unfold(s, g) {
    s.next = g;
    if (s.busy) return;
    s.busy = true;
    while (s.next && !closed) {
      const g = s.next;
      s.next = null;
      if (!s.view.last) s.told.textContent = 'Drawing …';
      const large = g.n > LARGEST, { places, wrong: why } = large ? { wrong: `Not drawn: it has more than ${whole(LARGEST)} nodes.` } : await s.layer.ask('lay', { n: g.n, links: g.links });
      if (closed) return;
      s.count.replaceChildren('nodes ', el('b', {}, whole(g.n)), '   links ', el('b', {}, whole(g.links.length / 2)));
      s.told.textContent = why || '';
      s.canvas.style.visibility = why ? 'hidden' : '';
      if (why) continue;
      scale(s, g);
      s.view.show(g, places);
      s.since = performance.now();
      view.explain();
      await settle(s.view, () => s.layer.ask('relax', 1), () => !closed && !(s.next && performance.now() - s.since > LOOK));
    }
    s.busy = false;
  }
  /** A network as the pictures want it: five numbers for each node (where it is in the box, its links, its own reach). */
  function network(n, links, spots = new Float32Array(n * 5), more = {}) {
    if (!more.address) for (const i of links) spots[i * 5 + 3]++;
    let least = Infinity, most = 0;
    for (let i = 3; i < spots.length; i += 5) { if (spots[i] < least) least = spots[i]; if (spots[i] > most) most = spots[i]; }
    return { n, links, spots, range: [least, most], facts: { depth: 1 }, ...more };
  }

  // ---- what is told
  const heading = el('h2'), meant = el('p'), marks = el('dl', { class: 'facts' }), rounds = el('p', { class: 'note' }), chart = el('div'), pieces = el('p', { class: 'note pieces', hidden: true });
  const go = el('button', { class: 'main', disabled: true, onclick: () => running ? rest() : search() }, 'Stop');
  const proof = el('p', { class: 'note' }), named = el('div', {}, el('p', { class: 'note' }, 'It is not known yet.')), fits = el('div', { class: 'fits' }), every = el('details', { hidden: true }, el('summary', {}, 'All numbers, the worst fit first'), el('div', { class: 'scroll' }));
  every.addEventListener('toggle', () => { if (every.open) list(); });
  const list = () => { if (compared) every.lastChild.replaceChildren(comparing(ends(compared.parts, compared).all, compared.parts, compared)); };
  const cells = [['distance', 'This cousin', 'All numbers of the two shapes are compared, and the differences are added up. 0 means that they agree in all of them. Two worlds that are unlike lie about 0.3 apart, networks of different kinds about 0.5. Three graphs with the cousin’s settings are grown, and this is their mean. The picture shows the nearest of them.'],
    ['seeds', 'Two seeds of the cousin', 'Two graphs with the cousin’s own settings and other luck are as far from each other as this. So no graph can come much nearer to the world.'],
    ['random', 'Chance, with as many links', 'A network with as many nodes and links as the world, and otherwise pure chance. A cousin must be clearly nearer than this.'],
    ['twin', 'Chance, the same links for each node', 'Here every node keeps its number of links, and only who is linked with whom is chance. A cousin must be clearly nearer than this too.']]
    .map(([key, label, about]) => { const value = el('dd', { class: key === 'distance' ? 'more' : '' }, '–'); marks.append(el('div', {}, el('dt', {}, label, ' ', tip(label, () => meaning(label, about))), value)); return [key, value]; });
  const steps = [];
  let seconds = 0;

  function tell() {
    const [title, text] = verdict(state);
    heading.textContent = title; meant.textContent = text;
    right.stirs.textContent = state.best ? `: ${SHORT[state.cousin]}` : '';
    for (const [key, cell] of cells) cell.textContent = reading(state[key]);
    rounds.textContent = `${whole(state.round)} round${state.round === 1 ? '' : 's'}, ${wide(seconds)}. ${running ? 'The longer it searches, the better it gets.' : 'The search rests. It can go on from here.'}`;
    chart.innerHTML = fall(steps, state);
  }

  // ---- the search
  let asked = null, growing = false;
  /** A better one was found: its settings and its numbers at once, its picture as soon as the last one was seen for a moment. */
  async function better(best) {
    asked = best;
    if (growing) return;
    growing = true;
    while (asked && !closed) {
      const best = asked;
      asked = null;
      const { grown, wrong: why } = await grower.ask('open', best);
      if (closed) return;
      if (why) { wrong.textContent = `The cousin does not grow: ${why}`; continue; }
      named.replaceChildren(el('p', {}, el('a', { href: `#/worldgen/${best}` }, el('code', {}, best))), el('p', {}, el('a', { class: 'button', href: `#/worldgen/${best}` }, 'Open it in 3DWorldGen')),
        el('dl', { class: 'said' }, rulesOf(grown.told, table).map(([q, a]) => el('div', {}, el('dt', {}, q), el('dd', {}, a)))));
      const moved = +grown.told.moved[0];
      proof.replaceChildren(el('b', {}, 'Alike is not the same.'), ' And a good cousin does not prove that the world is a space. ', moved > 0 ? `In this one ${number(moved, 1)}% of the links were moved: one end goes to any place in the box. Such links do not care who is near.` : 'Often a cousin is good only because many of its links are moved far away. In this one none is.');
      unfold(right, network(grown.n, grown.links, grown.spots, { address: best, facts: grown.facts }));
    }
    growing = false;
  }
  /** The numbers of the best so far. They belong to `state`, so nothing else may be asked in between. */
  async function compare() {
    const parts = state.parts, is = await searcher.ask('compared');
    if (closed || is.wrong) return;
    compared = { ...is, parts };
    const { worst, best } = ends(parts, compared);
    fits.replaceChildren(...[['What fits worst', worst], ['What fits best', best]].map(([title, names]) => el('section', {}, el('h3', {}, title), el('div', { class: 'scroll' }, comparing(names, parts, compared)))));
    every.hidden = false;
    if (every.open) list();
  }
  function rest() { running = false; go.textContent = 'Search on'; tell(); }
  async function search() {
    if (running) return;
    running = true; go.textContent = 'Stop';
    while (running && !closed) {
      const from = performance.now(), { state: now, found, wrong: why } = await searcher.ask('rounds', SLICE);
      if (closed) return;
      if (why) { rest(); go.disabled = true; wrong.textContent = `The search stopped: ${why}.`; return; }
      seconds += (performance.now() - from) / 1000;
      state = now;
      steps.push(...found);
      tell();
      if (found.length) { better(state.best); await compare(); }
    }
  }

  // ---- first the world
  const taken = el('button', { type: 'button', hidden: true, onclick: () => { enough = true; } }, 'Take it as it stands now');
  let enough = false;
  const halt = (title, text) => { left.told.textContent = ''; heading.textContent = title; meant.textContent = text; };
  async function begin() {
    const goal = Math.min(1e6, Math.max(1, +until.value));
    let net = handed(given, goal);
    if (net) address = given;
    else {
      left.told.textContent = 'Playing the world …';
      let is = await searcher.ask('world', given);
      if (closed) return;
      if (is.wrong) { halt('No world', 'So there is nothing to search for.'); wrong.replaceChildren(`This makes no world: ${is.wrong}. `, el('a', { href: '#/cousin' }, 'Choose another one')); return; }
      address = is.address;
      const from = performance.now();
      while (is.step < goal && !is.over && !is.many && !enough) {
        is = await searcher.ask('play', [goal, 100]);
        if (closed) return;
        if (is.wrong) { halt('No world', 'So there is nothing to search for.'); taken.hidden = true; wrong.textContent = `The world could not be played: ${is.wrong}.`; return; }
        left.told.textContent = `Playing the world: step ${whole(is.step)} of ${whole(goal)}`;
        left.count.replaceChildren('agents ', el('b', {}, whole(is.agents)), '   links ', el('b', {}, whole(is.links)));
        taken.hidden = performance.now() - from < 2000;
      }
      taken.hidden = true;
      net = await searcher.ask('net');
      if (closed) return;
      if (is.step < goal) wrong.textContent = is.over ? `This world died out at step ${whole(is.step)}.` : is.many ? `At step ${whole(is.step)} the world has more links than a browser can play on with. So this step is taken.` : '';
    }
    field.value = address; until.value = net.step;
    const here = `#/cousin/${address}/${net.step}`;
    if (decodeURIComponent(location.hash) !== here) history.replaceState(null, '', here);
    left.stirs.replaceChildren(` at step ${whole(net.step)}`);
    back.href = `#/world/${address}`; back.hidden = false;
    const g = network(net.n, net.links);
    left.told.textContent = '';
    unfold(left, g);
    const { state: first, wrong: why } = await searcher.ask('seek', { n: net.n, links: net.links });
    if (closed) return;
    if (why) { halt('No search', `${why[0].toUpperCase()}${why.slice(1)}.`); return; }
    state = first;
    told(g);
    const { table: t, wrong: none } = await grower.ask('table');
    if (closed) return;
    if (none) { wrong.textContent = none; return; }
    table = t; go.disabled = false;
    search();
  }
  /** Where a world has fallen into pieces it must be said what is compared. */
  function told(g) {
    const size = left.view.pieces(g).size;
    if (size.length < 2) return;
    const lone = size.filter(s => s === 1).length;
    pieces.hidden = false;
    pieces.replaceChildren(el('b', {}, `This world is in ${whole(size.length)} pieces.`), ` The largest one holds ${number(size[0] / g.n * 100, 1)}% of its agents${lone ? `, and ${whole(lone)} have no link at all` : ''}. The pictures show all of them. Compared are, for the whole network, how many nodes there are, how many have no link, how many pieces there are and how large the largest one is. All other numbers look at the largest piece alone. What the smaller pieces look like is not compared.${size[0] < g.n / 2 ? ' Here that leaves out most of the world, so its cousin says little about it.' : ''}`);
  }

  const back = el('a', { href: '#/world', hidden: true }, 'Back to the world');
  const view = views(sides.map(s => s.view), [stage], { COLOURS, ENDS, MEANS });
  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns both networks slowly', onclick: () => { turning = !turning; turn.setAttribute('aria-pressed', String(turning)); } }, 'Turn');
  heading.textContent = 'Not yet'; meant.textContent = 'First the world is played to its step. Then the search begins.';
  page.append(
    el('div', { class: 'desk' },
      el('div', {}, stage, taken,
        pieces,
        el('div', { class: 'row controls' }, el('div', { class: 'row' }, el('span', { class: 'note' }, 'Show the cousin'), seg([[true, 'From its links alone'], [false, 'In its box']], true, loose => right.view.stand(loose), 'How the cousin is shown'),
          tip('Two ways to show the cousin', () => meaning('Two ways to show the cousin', 'A world has no places: its agents only know who is linked with whom. So it is laid out from its links alone. Linked nodes pull on each other, and all push each other apart. The cousin is laid out in the same way, and only so can the two be compared. In its box every node stands where it was put when the graph was made.'))),
          el('div', { class: 'row' }, turn, el('button', { onclick: () => { for (const s of sides) s.view.graph.home(); } }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'), back)),
        el('div', { class: 'row controls' }, view.colours, view.styles),
        el('div', { class: 'row controls' }, view.looks, view.legend),
        view.means,
        el('div', { class: 'panel numbers' }, el('h2', {}, 'In numbers'), el('p', { class: 'note' }, 'The world’s agents are called nodes here, as in any network. The last column says how much of the whole distance comes from each number.'), fits, every)),
      el('div', { class: 'side' },
        el('div', { class: 'panel verdict' }, heading, meant, el('div', { class: 'row' }, go, rounds), el('h3', {}, 'How far from the world?'), marks, chart, proof),
        el('div', { class: 'panel named-panel' }, el('h2', {}, 'The cousin'), named))));

  view.wear();
  addEventListener('themechange', view.wear);
  begin();
  const draw = () => {
    const [a, b] = sides.map(s => s.view.graph);
    // Only one picture turns by itself, the other follows. It waits while either of them is held.
    a.spin = turning && !b.held;
    const pulled = [a, b].find(g => g.zoom !== zoom);
    if (pulled) a.zoom = b.zoom = zoom = pulled.zoom;
    a.draw(); b.draw();
    frame = requestAnimationFrame(draw);
  };
  frame = requestAnimationFrame(draw);
  return () => { closed = true; cancelAnimationFrame(frame); removeEventListener('themechange', view.wear); searcher.close(); grower.close(); for (const s of sides) s.layer.close(); };
}
