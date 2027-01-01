// Two networks beside each other, laid out from their links alone in the same way: the pages Cousin and Simpler.
import { GrownView, settle, LARGEST } from './grown-view.js';
import { helper } from './asking.js';
import { views } from './views.js';
import { el } from './dom.js';

const COLOURS = { links: 'Links', loops: 'Loops', groups: 'Neighbourhoods', pieces: 'Pieces' };
const ENDS = { links: ['fewest links', 'the most'], loops: ['in no loop', 'in many'] };
const MEANS = {
  links: 'How many neighbours a node has. The same colour means as many in both pictures.',
  loops: 'A link’s colour says in how many loops of three or four links it is, beside the other links of its own network. The first colour means it is in no loop at all, so cutting it would split the network.',
  groups: 'Nodes with the same colour are more linked with each other than with the rest. The two pictures choose their colours each for itself.',
  pieces: 'Nodes of the same colour hang together. The largest piece has the first colour, and nodes without a link are pale.',
};
/** For at least so long a network stays in the picture before the next one takes its place (milliseconds). */
const LOOK = 2500;
const whole = n => n.toLocaleString('en-US');

/** A network as the pictures want it: five numbers for each node (where it is in the box, its links, its own reach). */
export function network(n, links, spots = new Float32Array(n * 5), more = {}) {
  if (!more.address) for (const i of links) spots[i * 5 + 3]++;
  let least = Infinity, most = 0;
  for (let i = 3; i < spots.length; i += 5) { if (spots[i] < least) least = spots[i]; if (spots[i] > most) most = spots[i]; }
  return { n, links, spots, range: [least, most], facts: { depth: 1 }, ...more };
}

/** `names`: for each side what stands in the picture, and what it is called for those who cannot see it. `wrong` is where mistakes are told. */
export function pair(names, wrong, failed) {
  let closed = false, frame = 0, turning = false, zoom = 1;
  const sides = names.map(([name, label]) => {
    const canvas = el('canvas', { 'aria-label': label }), count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' }), stirs = el('span');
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

  const view = views(sides.map(s => s.view), [stage], { COLOURS, ENDS, MEANS });
  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns both networks slowly', onclick: () => { turning = !turning; turn.setAttribute('aria-pressed', String(turning)); } }, 'Turn');
  const buttons = [turn, el('button', { onclick: () => { for (const s of sides) s.view.graph.home(); } }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen')];
  const draw = () => {
    const [a, b] = sides.map(s => s.view.graph);
    // Only one picture turns by itself, the other follows. It waits while either of them is held.
    a.spin = turning && !b.held;
    const pulled = [a, b].find(g => g.zoom !== zoom);
    if (pulled) a.zoom = b.zoom = zoom = pulled.zoom;
    a.draw(); b.draw();
    frame = requestAnimationFrame(draw);
  };
  return {
    sides, stage, unfold, view, buttons,
    /** Once the pictures stand on the page. */
    start() { view.wear(); addEventListener('themechange', view.wear); frame = requestAnimationFrame(draw); },
    close() { closed = true; cancelAnimationFrame(frame); removeEventListener('themechange', view.wear); for (const s of sides) s.layer.close(); },
  };
}
