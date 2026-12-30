// Two worlds side by side. Which one do you like more? The choices rank the worlds.
import { LiveWorld } from './world.js';
import { views } from './views.js';
import { QUESTIONS, answer, plain } from './law.js';
import { program } from './explain.js';
import { data, el, local, number } from './dom.js';

const SPEEDS = [2, 4, 8, 16, 32, 64], KEY = 'gol.choices', ROUNDS = 3, SKIP = 1000;
const RPS = [[0, 1, -1], [-1, 0, 1], [1, -1, 0]];
// What stands beside the pictures: name of the reading, label, digits, and what it means.
const NUMBERS = [
  ['agents', 'Agents', 0, 'How many live now.'],
  ['life_kinds', 'Kinds of lives', 1, 'Agents lead the same kind of life when their tokens, links and age are about the same. The more kinds, the more variety.'],
  ['strategies', 'Kinds of mind', 0, 'How many minds give different answers.'],
  ['births', 'Births', 4, 'For each agent and step. 0: nothing moves any more.'],
  ['gini', 'Inequality', 2, '0: all have the same number of tokens. 1: one has everything.'],
  ['links_each', 'Links per agent', 2, 'All links, shared out over all agents.'],
];
// The answers: the button, and how much of a win it is for the left world. With neither, both lose against a world with 1,000 points. The same numbers as in lab/beauty.py.
const SAID = { left: ['Left is better', 1], 'slight-left': ['Left slightly better', 0.75], equal: ['Equally good', 0.5], 'slight-right': ['Right slightly better', 0.25], right: ['Right is better', 0], neither: ['Neither'] };

/** How simple a world is: the lines of the program that plays the same rules, without empty lines and notes. */
export function lines(address, is) {
  return program(plain(address, is), RPS).split('\n').filter(l => l.trim() && !l.trim().startsWith('#')).length;
}
/** Points as in chess, from the choices in order. The same sum as in lab/beauty.py. */
export function ladder(votes) {
  const points = {}, shown = {};
  for (const { left, right, said } of votes) {
    for (const x of [left, right]) { points[x] ??= 1000; shown[x] = (shown[x] || 0) + 1; }
    const got = SAID[said]?.[1];
    if (got === undefined) { for (const x of [left, right]) points[x] -= 48 / (1 + 10 ** ((1000 - points[x]) / 400)); continue; }
    const gain = 48 * (got - 1 / (1 + 10 ** ((points[right] - points[left]) / 400)));
    points[left] += gain; points[right] -= gain;
  }
  return { points, shown };
}
/** Who comes next: one of those shown least, against the one nearest in points that it has not met. */
export function pair(worlds, votes, chance = Math.random) {
  const { points, shown } = ladder(votes), p = x => points[x] ?? 1000, met = new Set(votes.flatMap(v => [`${v.left} ${v.right}`, `${v.right} ${v.left}`]));
  const last = new Set(votes.slice(-2).flatMap(v => [v.left, v.right])), luck = new Map(worlds.map(w => [w, chance()]));
  // After a few rounds only the better half plays on.
  const all = worlds.every(w => (shown[w] || 0) >= ROUNDS), half = [...worlds].sort((a, b) => p(b) - p(a)).slice(0, Math.max(8, worlds.length >> 1));
  const pool = (all ? half : worlds).filter(w => !last.has(w));
  const least = (a, b) => (shown[a] || 0) - (shown[b] || 0) || luck.get(a) - luck.get(b);
  const one = [...pool].sort(least)[0];
  const free = pool.filter(w => w !== one), fresh = free.filter(w => !met.has(`${one} ${w}`));
  const near = w => Math.abs(p(w) - p(one)) + 25 * (shown[w] || 0) + 20 * luck.get(w);
  const two = (fresh.length ? fresh : free).sort((a, b) => near(a) - near(b))[0];
  return chance() < 0.5 ? [one, two] : [two, one];
}

export async function show(page) {
  const { worlds } = await data('compare'), home = await local();
  const stored = () => { try { return JSON.parse(localStorage.getItem(KEY) || '[]'); } catch { return []; } };
  let votes = home ? await fetch('api/votes').then(r => r.json()) : stored();
  let playing = true, speed = 2, frame = 0, busy = false, since = performance.now();
  let goal = 0;

  const told = el('p', { class: 'note', role: 'status' }), wrong = el('p', { class: 'wrong', role: 'alert' }), ranks = el('div', { class: 'scroll' });
  const sides = ['Left', 'Right'].map(name => {
    const canvas = el('canvas', { 'aria-label': `The network of the ${name.toLowerCase()} world` }), count = el('div', { class: 'count' }), note = el('div', { class: 'told' });
    const s = { address: '', now: {}, step: 0, skips: 0, state: '', count, note, stage: el('div', { class: 'stage' }, canvas, count, note), cells: {} };
    s.world = new LiveWorld(canvas, { on: {
      wrong: w => { wrong.textContent = w; },
      draw: d => { s.step = d.step; count.replaceChildren('step ', el('b', {}, d.step.toLocaleString('en-US'))); s.state = d.n < 2 ? 'This world died.' : d.still >= 64 ? 'This world stands still.' : ''; tell(s); if (s.world.rings) view.explain(); },
      jumped: () => { s.skips = Math.max(0, s.skips - 1); tell(s); if (!skipping()) for (const x of sides) x.world.tell({ playing }); },
      opened: (a, told) => { s.lines = told.explained ? lines(s.address, told.is) : undefined; rules(); },
      lives: r => { s.now = { ...r, links_each: r.links / Math.max(1, r.agents) }; numbers(); },
    } });
    return s;
  });
  const [left, right] = sides, skipping = () => sides.some(s => s.skips);
  const view = views(sides.map(s => s.world), sides.map(s => s.stage));
  view.trades(false);
  const tell = s => { s.note.textContent = s.skips ? `Skipping to step ${goal.toLocaleString('en-US')} …` : s.state; };
  /** Both worlds skip to the same step, and play on together when both are there. */
  function skip() {
    goal = Math.max(goal, ...sides.map(s => s.step)) + SKIP;
    for (const s of sides) { s.skips++; s.world.tell({ playing: false }); s.world.tell({ jump: goal }); tell(s); }
  }
  const all = [...NUMBERS, ['lines', 'Lines of rules', 0, 'How long the program is that plays the same rules, on the page Learn. Fewer: simpler.']];
  for (const s of sides) s.box = el('div', {}, s.stage, el('dl', { class: 'facts' }, all.map(([k, label, , about]) => el('div', { title: about }, el('dt', {}, label), s.cells[k] = el('dd')))), s.cells.law = el('p', { class: 'note' }));
  const meant = el('details', {}, el('summary', {}, 'What the numbers mean'), el('ul', {}, all.map(([, label, , about]) => el('li', {}, el('b', {}, `${label}: `), about))));
  function numbers() {
    for (const [k, , digits] of NUMBERS) {
      const v = sides.map(s => s.now[k]);
      sides.forEach((s, i) => { s.cells[k].textContent = number(v[i], digits); s.cells[k].classList.toggle('more', v[i] > v[1 - i] * 1.1); });
    }
  }
  function rules() {
    sides.forEach((s, i) => {
      const n = sides.map(x => x.lines);
      if (!n.every(Boolean)) return;
      s.cells.lines.textContent = n[i] ? `${n[i]}` : '–';
      s.cells.lines.classList.toggle('more', n[i] < n[1 - i]);
      s.cells.law.replaceChildren(`Contested: ${QUESTIONS[0][3][answer(s.address, 'C')][1]}${/^C4[^A-Z]*y/.test(s.address) ? ', two trades' : ''} · `, el('a', { href: `#/old-world/${s.address}` }, 'Open'), ' · ', el('a', { href: `#/learn/${s.address}` }, 'Rules'));
    });
  }

  const play = el('button', { onclick: () => { playing = !playing; play.textContent = playing ? 'Pause' : 'Play'; if (!skipping()) for (const s of sides) s.world.tell({ playing }); } }, 'Pause');
  const speedText = el('span', { class: 'note' });
  const pace = el('input', { type: 'range', min: '0', max: String(SPEEDS.length - 1), value: String(speed), 'aria-label': 'Steps a second' });
  const paced = () => { speed = +pace.value; speedText.textContent = `${SPEEDS[speed]} steps a second`; for (const s of sides) s.world.tell({ speed: SPEEDS[speed] }); };
  pace.addEventListener('input', paced);
  const buttons = Object.entries(SAID).map(([k, [t]]) => el('button', { class: k === 'left' || k === 'right' ? 'main' : '', title: k === 'neither' ? 'You like none of the two' : undefined, onclick: () => say(k) }, t));

  function open([a, b]) {
    [left.address, right.address] = [a, b];
    goal = 0;
    for (const s of sides) { s.now = {}; s.lines = 0; s.step = 0; s.skips = 0; s.state = ''; tell(s); s.world.open(s.address); s.world.tell({ speed: SPEEDS[speed], playing }); }
    numbers();
    since = performance.now();
  }
  async function say(said) {
    if (busy) return;
    busy = true; wrong.textContent = '';
    const seen = s => ({ ...Object.fromEntries(NUMBERS.map(([k]) => [k, s.now[k]])), step: s.step, lines: s.lines });
    const vote = { left: left.address, right: right.address, said, seconds: Math.round((performance.now() - since) / 1000), seen: { left: seen(left), right: seen(right) } };
    try {
      if (home) {
        const r = await fetch('api/vote', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(vote) });
        if (!r.ok) throw new Error('The lab did not take the choice.');
      }
      votes = [...votes, vote];
      if (!home) try { localStorage.setItem(KEY, JSON.stringify(votes)); } catch { /* kept for the visit */ }
      list();
      open(pair(worlds, votes));
    } catch (e) { wrong.textContent = e.message; }
    busy = false;
  }
  function list() {
    const { points, shown } = ladder(votes), long = Object.fromEntries(votes.flatMap(v => [[v.left, v.seen?.left?.lines], [v.right, v.seen?.right?.lines]]).filter(([, n]) => n)), best = Object.keys(points).sort((a, b) => points[b] - points[a]).slice(0, 10);
    told.textContent = votes.length ? `${votes.length} choice${votes.length > 1 ? 's' : ''} so far. ${worlds.filter(w => shown[w]).length} of the ${worlds.length} worlds in this round were shown.` : `${worlds.length} worlds take part. Nothing is chosen yet.`;
    ranks.replaceChildren(...(best.length ? [el('table', {}, el('thead', {}, el('tr', {}, ['', 'World', 'Points', 'Shown', 'Lines of program'].map(t => el('th', {}, t)))),
      el('tbody', {}, best.map((a, i) => el('tr', {}, el('td', {}, String(i + 1)), el('td', {}, el('a', { href: `#/old-world/${a}` }, el('code', {}, a))), el('td', {}, String(Math.round(points[a]))), el('td', {}, String(shown[a])), el('td', {}, String(long[a] ?? '–'))))))] : []));
  }

  page.append(
    el('div', { class: 'head' }, el('h1', {}, 'Compare'), el('p', { class: 'lead' }, 'Watch both for a while. Which world do you like more?')),
    el('div', { class: 'row controls' }, view.colours, view.styles),
    el('div', { class: 'pair' }, left.box, right.box),
    el('div', { class: 'row votes', role: 'group', 'aria-label': 'Your choice' }, buttons), wrong,
    el('div', { class: 'row controls' }, el('div', { class: 'row' }, play, el('button', { title: 'Both worlds go on by 1,000 steps at once', onclick: skip }, 'Skip 1,000 steps'), pace, speedText, el('button', { onclick: () => { for (const s of sides) s.world.graph.home(); } }, 'Fit')), view.legend),
    el('div', { class: 'row controls' }, view.looks),
    view.means,
    meant,
    el('h2', {}, 'Your ranking'), told, ranks,
    el('p', { class: 'note' }, `Beauty and simplicity count together: a very simple world that is a little less beautiful is worth as much. Points work as in chess. “Slightly better” lies halfway between a win and a draw. With “Neither” both lose points. ${home ? 'Your choices go to the lab, which will look for more worlds like those you prefer.' : 'Your choices stay in this browser.'}`));
  view.wear();
  addEventListener('themechange', view.wear);
  list(); paced();
  open(pair(worlds, votes));
  const draw = () => { for (const s of sides) s.world.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', view.wear); for (const s of sides) s.world.close(); };
}
