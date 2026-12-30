// 3DWorldGen: graphs grown from points in a box without an edge. The rules stand in engine/src/geo.rs, and grow-worker.js runs them.
import { GrownView, settle, LARGEST } from './grown-view.js';
import { helper } from './asking.js';
import { views, seg } from './views.js';
import { afloat } from './afloat.js';
import { menus, numbered } from './grow-menus.js';
import { slice, curve } from './grow-slice.js';
import { row, tip, meaning } from './rules.js';
import { el, number } from './dom.js';

const FIRST = 'GP5-K0-W1-N4096-S1';
const STARTS = [
  ['GP0-K0-N4096-S1', 'Points by chance, one radius'], ['GP1-K0-N4096-S1', 'A cubic grid'], ['GP1j0.6-K2-N4096-S1', 'A shaken grid, the closest 6'], ['GP3-K0m12-N4000-S1', 'Oranges in a pile'],
  [FIRST, 'Fractal noise, the largest piece'], ['GP8-K2n4-N6000-S2', 'A sponge about to fall apart'], ['GP7-K2n5-N5000-S1', 'Flights: groups of groups'], ['GP6-K0-W1-N6000-S3', 'A cascade'],
  ['GP0-K1v2-N4096-S1', 'A few large hubs'], ['GP0-K4f2p4-N4096-S1', 'Links of every length'], ['GP0-K0-M5-N4096-S1', 'A small world: 5% of links go anywhere'], ['GP4w3c2-K3-N6000d0.15-S1', 'A slab of blobs'],
];
const COLOURS = { links: 'Links', crowds: 'Crowding', loops: 'Loops', pieces: 'Pieces' };
const ENDS = { links: ['fewest links', 'the most'], crowds: ['much room', 'a crowd'], loops: ['in no loop', 'in many'] };
const MEANS = {
  links: 'How many neighbours a point has. The room a ball takes up shows it too.',
  crowds: 'How many other points stand close by, linked or not.',
  loops: 'A link’s colour says in how many loops of three or four links it is, beside the other links. The first colour means it is in no loop at all, so cutting it would split the graph. A point has the average colour of its links.',
  pieces: 'Points of the same colour hang together. The largest piece has the first colour, and lone points are pale.',
};
const FACTS = [['nodes', 'Nodes', 0], ['links', 'Links', 0], ['links_per_node', 'Links per node', 2, 'How many links a node has on average. Every link counts at both its ends.'],
  ['equal_radius', 'Equal radius', 4, 'The radius of a ball that holds as many points as a node has links, if all points stood evenly. So all rules can be compared, also those without a radius. The box is 1 wide.'],
  ['mean_length', 'Mean link length', 4, 'The box is 1 wide. Lengths are measured the short way around.'], ['longest', 'Longest link', 3],
  ['most_links', 'Most links of a node', 0], ['clustering', 'Clustering', 3, 'Of all pairs of neighbours of a node, the share that is linked too. It counts closed corners among all corners.'],
  ['pieces', 'Pieces', 0, 'Parts of the graph that are not linked with each other. A lone point is a piece too.'], ['largest', 'In the largest piece', '%'], ['in_loops', 'Links in a loop', '%', 'Cut such a link, and its two ends still find each other another way.'], ['ms', 'Milliseconds to grow', 0]];
const REACH = { radius: ['Radius', 4], reach: ['Reach', 4, 'The distance in which the chance is measured. For the two curves it has fallen to about a third there, and the power law begins to fall there.'], largest_radius: ['Radii', 3] };

export function show(page, [given]) {
  let address = given || FIRST, frame = 0, known = null, table = null, waiting = null, busy = false, closed = false;
  const canvas = el('canvas', { 'aria-label': 'The graph in its box, in three dimensions' }), free = el('canvas', { 'aria-label': 'The same graph, laid out from its links alone' });
  const count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' }, 'Growing …'), stirs = el('span');
  const boxed = el('div', { class: 'view' }, canvas, el('div', { class: 'named' }, 'In its box')), linked = el('div', { class: 'view' }, free, el('div', { class: 'named' }, 'From its links alone', stirs));
  const stage = el('div', { class: 'stage both' }, boxed, linked, count, told);
  const field = el('input', { value: address, 'aria-label': 'The number of a graph', spellcheck: 'false' }), wrong = el('p', { class: 'wrong', role: 'alert' });
  const failed = e => { told.textContent = ''; wrong.textContent = `The graph could not grow: ${e.message || 'the browser did not start the engine'}`; };
  // The second one lays graphs out from their links, so that the rules answer at once meanwhile.
  const grower = helper('./grow-worker.js', failed), layer = helper('./grow-worker.js', failed), ask = grower.ask;

  const world = new GrownView(canvas, async name => {
    const g = world.last, { colour, wrong: why } = await ask('colour', name);
    if (why) wrong.textContent = why; else if (world.last === g) { world.take(colour); if (loose.last === g) loose.take(colour); if (world.colour === name) view.explain(); }
  });
  const loose = new GrownView(free, () => {}, true);
  const pick = i => { const at = world.pick(i); if (loose.last === world.last) loose.pick(at); return at; };

  let next = null, laying = false;
  /** Lays a graph out from its links alone, picture by picture. Only the newest one is followed. */
  async function unfold(g) {
    next = g;
    if (laying) return;
    laying = true;
    while (next && !closed) {
      const g = next;
      next = null;
      if (linked.hidden || !g.n) continue;
      if (g.n > LARGEST) { free.style.visibility = 'hidden'; stirs.textContent = `: too large, more than ${LARGEST.toLocaleString('en-US')} nodes`; continue; }
      stirs.textContent = ' …';
      const { places, wrong: why } = await layer.ask('lay', g.address);
      if (why) { stirs.textContent = `: ${why}`; continue; }
      if (next) continue;
      stirs.textContent = '';
      free.style.visibility = '';
      loose.rings = loose.crowds = null;
      loose.focus = world.focus;
      loose.show(g, places);
      loose.take({ rings: world.rings, crowds: world.crowds });
      await settle(loose, () => layer.ask('relax', 1), () => !next && !closed && !linked.hidden);
    }
    laying = false;
  }
  const cut = slice(i => { pick(i); point(i); }, async z => { const { slice: s } = await ask('slice', [z, 100]); if (s) cut.shade(s); });
  const facts = el('dl', { class: 'facts' }), chart = el('div');

  /** Grows a graph. While one is growing only the last wish waits, so that a slider can be pulled. */
  async function go(text, same = false) {
    waiting = [text, same];
    if (busy) return;
    busy = true;
    while (waiting && !closed) {
      const [next, keep] = waiting;
      waiting = null;
      const slow = setTimeout(() => { told.textContent = 'Growing …'; }, 250);
      const { grown, wrong: why } = await ask('open', next);
      clearTimeout(slow);
      told.textContent = '';
      wrong.textContent = why ? `These rules make no graph: ${why}.` : '';
      if (grown) opened(grown, keep); else if (known && !waiting) rules?.fill(known.told);
    }
    busy = false;
  }
  function opened(g, same) {
    const points = same && known && ['points', 'number', 'depth', 'seed'].every(k => known.told[k][0] === g.told[k][0]) && known.n === g.n;
    known = g; address = g.address;
    if (document.activeElement !== field || !same) field.value = address;
    if (decodeURIComponent(location.hash) !== `#/worldgen/${address}`) history.replaceState(null, '', `#/worldgen/${address}`);
    rules?.fill(g.told);
    world.show(g);
    unfold(g);
    view.explain();
    const f = g.facts;
    count.replaceChildren('nodes ', el('b', {}, f.nodes.toLocaleString('en-US')), '   links ', el('b', {}, f.links.toLocaleString('en-US')), ...world.leftOut > 1 ? [`   (one of ${world.leftOut} is drawn)`] : []);
    const patterned = ['cubic', 'body', 'face'].includes(g.told.points[0]) && f.placed !== +g.told.number[0];
    if (!f.nodes) told.textContent = 'Nothing is left of this graph.';
    else if (patterned) told.textContent = `${f.placed.toLocaleString('en-US')} points fill this pattern without a gap.`;
    else if (known.told.mean[3] === '' && !changed(g) && f.links_per_node < 0.9 * g.told.mean[0]) told.textContent = `There cannot be more than ${number(f.links_per_node, 1)} links for each point here.`;
    const reach = Object.keys(REACH).find(k => k in f), [name, digits, about] = REACH[reach];
    const rows = [...FACTS]; rows.splice(3, 0, [reach, name, digits, about]);
    facts.replaceChildren(...rows.map(([key, label, digits, about]) => {
      const v = key === 'ms' ? g.ms : f[key], text = key === 'largest_radius' ? `${number(f.smallest_radius, digits)} to ${number(v, digits)}` : digits === '%' ? `${number(v * 100, 1)}%` : digits ? number(v, digits) : Math.round(v).toLocaleString('en-US');
      return el('div', {}, el('dt', {}, label, about && tip(label, () => meaning(label, about))), el('dd', {}, text));
    }));
    chart.replaceChildren(...curve(g));
    cut.show(g, points);
  }
  const changed = g => ['moved', 'cut', 'leaves', 'limit', 'pieces', 'lone', 'small_pieces'].some(k => g.told[k][1]);
  function point(i) { told.textContent = i < 0 ? '' : `${known.spots[i * 5 + 3]} links${known.spots[i * 5 + 4] ? `, reaches ${number(known.spots[i * 5 + 4], 3)}` : ''}, at ${[0, 1, 2].map(k => number(known.spots[i * 5 + k], 2)).join(', ')}`; }

  // The menus come from the table of the engine.
  let rules = null;
  const any = async () => { const { number: next, wrong: why } = await ask('any', [address, Math.floor(Math.random() * 2 ** 32)]); if (next) go(next); else wrong.textContent = why; };
  const help = el('span'), settings = el('div', { class: 'settings' }, el('h2', {}, 'The rules'));
  const start = el('select', { onchange: () => { if (start.value) go(start.value); start.value = ''; } }, el('option', { value: '' }, 'choose a graph'), STARTS.map(([k, t]) => el('option', { value: k }, t)));
  ask('table').then(({ table: t, wrong: why }) => {
    if (why) { told.textContent = ''; wrong.textContent = `The rules cannot be shown: ${why}`; return; }
    table = t;
    rules = menus(table, (name, value) => go(`${waiting?.[0] || address};${name}=${value}`, true));
    help.replaceWith(numbered(table));
    settings.append(el('div', { class: 'before' }, row('Begin with', start, tip('Graphs to begin with', () => meaning('Graphs to begin with', 'A few graphs that are unlike each other. Take one and change it with the menus below.')))), rules.box);
    if (known) rules.fill(known.told);
  });

  const top = el('div', { class: 'top' },
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); go(field.value.trim()); } }, field, help,
      el('button', { class: 'main' }, 'Open'),
      el('button', { type: 'button', title: 'All rules by chance, with as many points', onclick: any }, '⚄ Random graph'),
      el('button', { type: 'button', title: 'The same rules with other luck', onclick: () => known && go(`${address};seed=${(+known.told.seed[0] + 1) % 2 ** 32}`) }, 'Next seed')),
    wrong);
  const view = views([world, loose], [stage], { COLOURS, ENDS, MEANS });
  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns the graph slowly', onclick: () => { const on = world.graph.spin = loose.graph.spin = !world.graph.spin; turn.setAttribute('aria-pressed', String(on)); } }, 'Turn');
  const float = afloat(stage, top);
  function which(name) { boxed.hidden = name === 'links'; linked.hidden = name === 'box'; stage.classList.toggle('both', name === 'both'); if (!linked.hidden && known && loose.last !== known) unfold(known); }
  page.append(
    el('div', { class: 'head' }, el('h1', {}, '3DWorldGen')),
    el('p', { class: 'lead' }, 'Graphs made from points in a box. First the points are put into it, then those near each other are linked, then some of it is taken away again. The box has no edge and no middle: who leaves it on one side comes in on the other. Nothing lives here: these are networks to look at, and to compare worlds with.'),
    top,
    el('div', { class: 'desk' },
      el('div', {}, float.perch,
        el('div', { class: 'row controls' },
          el('div', { class: 'row' }, el('span', { class: 'note' }, 'Show'), seg([['both', 'Both'], ['box', 'In its box'], ['links', 'From its links alone']], 'both', which, 'Which pictures are shown'),
            tip('Two pictures of one graph', () => meaning('Two pictures of one graph', 'The first shows every node where it stands in the box. The second forgets where that is. It knows only who is linked with whom, and lays the graph out as the page World does: linked nodes pull on each other, and all push each other apart. So it can be compared with a world, which has no places at all. A box without an edge closes on itself, so what is a cube on the left often becomes round on the right. A click on a node marks it in both.'))),
          el('div', { class: 'row' }, el('span', { class: 'note' }, 'Links across the edge'), seg([[true, 'Up to the edge'], [false, 'Hidden']], true, on => { world.across = on; if (world.last) world.paint(); }, 'Links across the edge')),
          el('div', { class: 'row' }, turn, el('button', { onclick: () => { world.graph.home(); loose.graph.home(); } }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'))),
        el('div', { class: 'row controls' }, view.colours, view.styles),
        el('div', { class: 'row controls' }, view.looks, view.legend),
        view.means,
        el('div', { class: 'panel numbers' }, el('h2', {}, 'In numbers'), facts)),
      el('div', { class: 'side' },
        el('div', { class: 'panel' }, el('h2', {}, 'A cut through the box'), cut.box, cut.says),
        el('div', { class: 'panel' }, el('h2', {}, 'Chance of a link'), chart))),
    settings);

  for (const v of [world, loose]) v.graph.steer(i => { if (!v.last || v.last !== world.last) return; const at = pick(i); point(at); if (at >= 0) cut.look(at); });
  const wear = () => { view.wear(); if (known) cut.draw(); };
  view.wear();
  addEventListener('themechange', wear);
  const size = new ResizeObserver(() => cut.draw());
  size.observe(cut.box);
  go(address);
  const draw = () => { if (!boxed.hidden) world.graph.draw(); if (!linked.hidden) loose.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { closed = true; cancelAnimationFrame(frame); removeEventListener('themechange', wear); size.disconnect(); float.close(); grower.close(); layer.close(); };
}
