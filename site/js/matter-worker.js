// Plays a living space with matter off the page, and finds a place in the picture for every agent.
import { Space, Matter } from './matter.js';

const HOT = 0.5, COLD = 0.14, COOLING = 600; // the heat falls from the first to the second in so many rounds
const REPLACED = 0.01, SHARE = 0.05; // of all agents in one round, and tokens of each colour for each agent, as in T17
let space, matter, spots, born, first, marks, mark, options, seed;
let playing = true, speed = 8, round = 0, turns = 0, owed = 0, debt = 0, heat = HOT, cooling = true, living = true, warm = 1, last = 0, told = 0, timer = null, calm = 0, offset = 0;

/**
 * The space closes on itself, as the skin of a ball does, but with one dimension more. So it is laid out in four directions, where it has room,
 * and the page shows three of them. Agents push each other away, and links pull.
 */
function relax() {
  const all = space.all, n = all.length, at = new Float32Array(n * 4), f = new Float32Array(n * 4), place = new Map();
  for (let i = 0; i < n; i++) { place.set(all[i], i); at.set(spots.get(all[i]).subarray(0, 4), i * 4); }
  // In large worlds each agent feels only every second or third other one in a round, and the next round others.
  const each = Math.ceil(n / 1200), from = offset++ % each;
  for (let i = 0; i < n; i++) {
    const x = at[i * 4], y = at[i * 4 + 1], z = at[i * 4 + 2], w = at[i * 4 + 3];
    let a = 0, b = 0, c = 0, d = 0;
    for (let q = from * 4; q < n * 4; q += each * 4) {
      const p = x - at[q], r = y - at[q + 1], s = z - at[q + 2], t = w - at[q + 3], push = each / (p * p + r * r + s * s + t * t + 0.3);
      a += p * push; b += r * push; c += s * push; d += t * push;
    }
    const mine = space.near.get(all[i]);
    for (const j of mine) {
      const q = place.get(j) * 4, pull = 1 / Math.sqrt(Math.min(mine.size, space.near.get(j).size));
      a -= (x - at[q]) * pull; b -= (y - at[q + 1]) * pull; c -= (z - at[q + 2]) * pull; d -= (w - at[q + 3]) * pull;
    }
    f[i * 4] = a; f[i * 4 + 1] = b; f[i * 4 + 2] = c; f[i * 4 + 3] = d;
  }
  const middle = [0, 0, 0, 0];
  for (let i = 0; i < n * 4; i++) middle[i & 3] += at[i] / n;
  for (let i = 0; i < n; i++) {
    const s = spots.get(all[i]);
    let fast = 0;
    for (let k = 0; k < 4; k++) { s[4 + k] = (s[4 + k] + f[i * 4 + k] * 0.09 * warm) * 0.72; fast += s[4 + k] ** 2; }
    fast = Math.min(1, 6 / Math.sqrt(fast));
    for (let k = 0; k < 4; k++) { s[4 + k] *= fast; s[k] += s[4 + k] - middle[k] * 0.1; }
  }
  warm = Math.max(0.12, warm * 0.985);
}

function birth([mother, child]) {
  const s = spots.get(mother), near = new Float32Array(8);
  for (let k = 0; k < 4; k++) near[k] = s[k] + (Math.random() - 0.5) * 0.4;
  spots.set(child, near);
  born.set(child, turns);
}

function open() {
  space = new Space(options.agents, seed); matter = null;
  spots = new Map(space.all.map(i => [i, Float32Array.from({ length: 8 }, (_, k) => k < 4 ? Math.random() - 0.5 : 0)]));
  born = new Map(space.all.map(i => [i, 0]));
  round = turns = owed = debt = 0; warm = 1; calm = 0; heat = HOT; told = 0; marks = new Map(); mark = 0;
}

function fill() {
  matter = new Matter(space, { each: Math.round(options.agents * SHARE), push: options.push ? 0.12 : 0, seed });
  first = new Set(space.all);
}

function play() {
  if (cooling) heat = Math.max(COLD, heat * (COLD / HOT) ** (1 / COOLING));
  for (let k = 0; k < matter.at.length; k++) matter.step(heat);
  if (living) for (debt += REPLACED * options.agents; debt >= 1; debt--) {
    const done = matter.turn();
    if (!done) break;
    turns++;
    spots.delete(done.gone); born.delete(done.gone);
    done.births.forEach(birth);
  }
  round++;
}

/** Lumps keep their colour while most of their packets stay together. */
function named() {
  const { of, sizes } = matter.lumps(), lumps = new Map(), now = new Map(), taken = new Set();
  for (const [i, lump] of of) { if (!lumps.has(lump)) lumps.set(lump, []); lumps.get(lump).push(i); }
  const name = new Map();
  for (const places of [...lumps.values()].sort((a, b) => b.length - a.length)) {
    const votes = new Map();
    for (const i of places) { const m = marks.get(matter.has.get(i)[0]); if (m !== undefined && !taken.has(m)) votes.set(m, (votes.get(m) || 0) + 1); }
    let mine = -1, most = 0;
    for (const [m, v] of votes) if (v > most) { most = v; mine = m; }
    if (mine < 0) mine = mark++;
    taken.add(mine);
    for (const i of places) { name.set(i, [mine, places.length]); now.set(matter.has.get(i)[0], mine); }
  }
  marks = now;
  return { name, sizes };
}

function draw() {
  const all = space.all, n = all.length, place = new Map(all.map((i, k) => [i, k]));
  const at = new Float32Array(n * 4), about = new Int32Array(n * 6), links = [];
  const { name, sizes } = matter ? named() : { name: new Map(), sizes: [] };
  for (let k = 0; k < n; k++) {
    const i = all[k], has = matter?.has.get(i), lump = name.get(i);
    at.set(spots.get(i).subarray(0, 4), k * 4);
    about.set([i, has ? (has[0] >= 0) + 2 * (has[1] >= 0) + 4 * (has[2] >= 0) : 0, lump ? lump[0] : -1, lump ? lump[1] : 0, turns - born.get(i), space.near.get(i).size], k * 6);
    for (const j of space.near.get(i)) if (i < j) links.push(k, place.get(j));
  }
  const pairs = Uint32Array.from(links), now = performance.now(), say = { n, at, about, links: pairs, round, heat, ages: turns / options.agents, growing: !matter, sizes, of: matter ? matter.at.length / 3 : 0 };
  if (matter && now - told > 1000) {
    told = now;
    let clean = 0, old = 0;
    for (const i of all) { clean += space.clean(i); old += first.has(i); }
    say.state = { clean: clean / n, old, free: space.free.length };
  }
  postMessage(say, [at.buffer, about.buffer, pairs.buffer]);
}

function loop() {
  const now = performance.now(), until = now + 45;
  if (!matter) {
    // The space grows out of eight agents, the faster the larger it is.
    for (let k = Math.ceil(space.all.length / 25); k-- && space.all.length < options.agents;) { const b = space.grow(); if (!b) break; birth(b); }
    warm = 1;
    if (space.all.length >= options.agents && ++calm > 25) { fill(); calm = 0; }
  } else if (playing) {
    owed = Math.min(owed + (now - last) / 1000 * speed, speed / 4 + 1);
    while (owed >= 1 && performance.now() < until) { play(); owed--; }
    calm = 0;
  }
  last = now;
  if (!matter || calm < 200) { relax(); draw(); calm += matter ? 1 : 0; }
  timer = setTimeout(loop, Math.max(4, 33 - (performance.now() - now)));
}

onmessage = ({ data }) => {
  if ('open' in data) { clearTimeout(timer); ({ seed, ...options } = data.open); open(); last = performance.now(); loop(); }
  if ('playing' in data) { playing = data.playing; calm = 0; }
  if ('speed' in data) speed = data.speed;
  if ('heat' in data) { heat = data.heat; calm = 0; }
  if ('cooling' in data) cooling = data.cooling;
  if ('living' in data) living = data.living;
  if ('push' in data) { options.push = data.push; if (matter) matter.push = data.push ? 0.12 : 0; }
  if ('skip' in data && matter) {
    // In small pieces, so that the picture tells how far it is.
    clearTimeout(timer);
    let left = data.skip;
    const on = () => {
      const until = performance.now() + 200;
      while (left && performance.now() < until) { play(); left--; }
      warm = 0.5; relax(); draw();
      postMessage({ left });
      calm = 0; last = performance.now(); owed = 0;
      timer = setTimeout(left ? on : loop, 0);
    };
    on();
  }
};
