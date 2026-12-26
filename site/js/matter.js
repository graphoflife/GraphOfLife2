// A living space with matter in it (tree T): the rule of lab/tissue.py `strict` and lab/matter.py `push`, for the browser.
// Agents die and divide so that the network stays a space of three dimensions, and tokens of three colours wander on it.
// tests/matter.mjs plays both programs with the same luck and compares them, link for link and token for token.

/** Chance from a seed. */
export class Luck {
  constructor(seed) { this.a = seed >>> 0; }
  random() {
    this.a = (this.a + 0x6D2B79F5) >>> 0;
    let t = this.a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
  below(n) { return Math.floor(this.random() * n); }
  choice(list) { return list[this.below(list.length)]; }
  shuffle(list) { for (let i = list.length - 1; i > 0; i--) { const j = this.below(i + 1); [list[i], list[j]] = [list[j], list[i]]; } return list; }
}

const up = (a, b) => a - b;
/** How many ones a number of 32 bits has. */
const bits = v => { v -= v >>> 1 & 0x55555555; v = (v & 0x33333333) + (v >>> 2 & 0x33333333); return Math.imul(v + (v >>> 4) & 0x0F0F0F0F, 0x01010101) >>> 24; };

/** Eight agents: four pairs. Each is linked with all but its partner. It is the smallest closed space of three dimensions. */
function pairs(k) {
  const near = new Map();
  for (let i = 0; i < 2 * k; i++) near.set(i, new Set(Array.from({ length: 2 * k }, (_, j) => j).filter(j => j !== i && j !== (i ^ 1))));
  return near;
}

export class Space {
  constructor(agents, seed) {
    this.agents = agents;
    this.near = pairs(4);
    this.all = [...this.near.keys()];
    this.name = this.all.length;
    this.sorted = new Map();
    this.free = [];
    this.luck = new Luck(seed);
    // Who cannot pay for four links at the border has no chance: in a clean space no ring is shorter. The lab asks them all the same. Not asking
    // changes nothing but the luck used up, and is much faster. Only the test turns it off, to compare with the lab step for step.
    this.quick = true;
  }

  /** The neighbours of an agent, in order. */
  list(i) { let l = this.sorted.get(i); if (!l) this.sorted.set(i, l = [...this.near.get(i)].sort(up)); return l; }
  join(a, b) { this.near.get(a).add(b); this.near.get(b).add(a); this.sorted.delete(a); this.sorted.delete(b); }
  part(a, b) { this.near.get(a).delete(b); this.near.get(b).delete(a); this.sorted.delete(a); this.sorted.delete(b); }

  /** From one agent on to neighbours with more links (or fewer), until nobody near by has more. */
  walk(i, more) {
    for (;;) {
      const n = this.near.get(i).size, on = this.list(i).filter(j => more ? this.near.get(j).size > n : this.near.get(j).size < n);
      if (!on.length) return i;
      i = this.luck.choice(on);
    }
  }

  /** How many triangles would close that were open before, if `i` died and `j` became its heir. */
  closed(i, j) {
    const mine = this.near.get(i), his = this.near.get(j);
    let sum = 0;
    for (const k of mine) if (k !== j && !his.has(k)) for (const x of this.near.get(k)) if (x !== i && his.has(x) && !mine.has(x)) sum++;
    return sum;
  }
  leavesTrace(i) { for (const j of this.near.get(i)) if (!this.closed(i, j)) return false; return true; }

  /** Somebody who can die without a trace. The turn walks to fewer links; if that one cannot, somebody else is asked. */
  whoDies() {
    for (let k = 20 * this.all.length + 1000; k--;) {
      let gone = this.walk(this.luck.choice(this.all), false);
      if (this.leavesTrace(gone)) gone = this.luck.choice(this.all);
      if (!this.leavesTrace(gone)) return gone;
    }
    return null;
  }

  /** An agent dies. One neighbour, the heir, is linked with all its neighbours. Gives out the heir and how many links are lost. */
  die(i) {
    const mine = this.near.get(i), strangers = j => { let n = 0; for (const k of mine) if (k !== j && !this.near.get(j).has(k)) n++; return n; };
    const ways = this.luck.shuffle([...this.list(i)]);
    let heir = null, low = Infinity, few = Infinity;
    for (const j of ways) {
      const c = this.closed(i, j), n = this.near.get(j).size - 1 + strangers(j);
      if (c < low || c === low && n < few) { heir = j; low = c; few = n; }
    }
    for (const j of [...mine]) this.part(i, j);
    this.near.delete(i); this.sorted.delete(i);
    let made = 0;
    for (const j of ways) if (j !== heir && !this.near.get(heir).has(j)) { this.join(heir, j); made++; }
    // The heir may also be another one who now knows all the others: the first of them in order.
    const old = ways.sort(up), first = old.find(h => old.every(j => j === h || this.near.get(h).has(j)));
    return { heir: first, lost: old.length - made };
  }

  /**
   * The border along which an agent can share its neighbours fairly. Everybody on it knows equally many of the others, but not all of them,
   * and knows somebody on each side. Each side hangs together. Of all such borders with at most `most` agents: the one with the most equal sides.
   */
  border(i, most = Infinity) {
    // The neighbours are numbered, and a group of them is two numbers of 32 bits: which of them are in it.
    const mine = this.list(i), all = this.near.get(i), n = mine.length;
    if (n > 64) return null;
    const place = new Map(mine.map((j, k) => [j, k])), A = new Int32Array(n), B = new Int32Array(n), wave = [];
    for (let k = 0; k < n; k++) for (const x of this.near.get(mine[k])) if (all.has(x)) { const q = place.get(x); if (q < 32) A[k] |= 1 << q; else B[k] |= 1 << q - 32; }
    let best = Infinity, found = null;
    for (const first of this.luck.shuffle(mine.map((_, k) => k))) {
      let oneA = first < 32 ? 1 << first : 0, oneB = first < 32 ? 0 : 1 << first - 32, one = 1, edgeA = A[first], edgeB = B[first], edge = bits(edgeA) + bits(edgeB);
      while (one + edge < n) {
        const uneven = Math.abs(n - edge - 2 * one);
        wave.length = 0;
        for (let m = edgeA; m; m &= m - 1) wave.push(31 - Math.clz32(m & -m));
        for (let m = edgeB; m; m &= m - 1) wave.push(63 - Math.clz32(m & -m));
        if (!edge) break;
        if (edge <= most && uneven < best) {
          const same = bits(A[wave[0]] & edgeA) + bits(B[wave[0]] & edgeB), farA = ~(oneA | edgeA), farB = ~(oneB | edgeB);
          if (same !== edge - 1 && wave.every(j => (A[j] & farA || B[j] & farB) && bits(A[j] & edgeA) + bits(B[j] & edgeB) === same)) {
            // Does the far side hang together?
            const start = mine.findIndex((_, k) => k < 32 ? farA >>> k & 1 : farB >>> k - 32 & 1), rest = [start];
            let seenA = start < 32 ? 1 << start : 0, seenB = start < 32 ? 0 : 1 << start - 32;
            while (rest.length) {
              const j = rest.pop(), newA = A[j] & farA & ~seenA, newB = B[j] & farB & ~seenB;
              seenA |= newA; seenB |= newB;
              for (let m = newA; m; m &= m - 1) rest.push(31 - Math.clz32(m & -m));
              for (let m = newB; m; m &= m - 1) rest.push(63 - Math.clz32(m & -m));
            }
            if (bits(seenA) + bits(seenB) === n - one - edge) { best = uneven; found = [oneA, oneB, edgeA, edgeB]; }
          }
        }
        this.luck.shuffle(wave);
        let j = -1, low = Infinity;
        for (const k of wave) { const c = bits(A[k] & ~(oneA | edgeA)) + bits(B[k] & ~(oneB | edgeB)); if (c < low) { low = c; j = k; } }
        if (j < 32) oneA |= 1 << j; else oneB |= 1 << j - 32;
        one++;
        edgeA = (edgeA | A[j]) & ~oneA; edgeB = (edgeB | B[j]) & ~oneB; edge = bits(edgeA) + bits(edgeB);
      }
    }
    if (!found) return null;
    const group = (a, b) => new Set(mine.filter((_, k) => k < 32 ? a >>> k & 1 : b >>> k - 32 & 1));
    return { one: group(found[0], found[1]), edge: group(found[2], found[3]) };
  }

  /** An agent divides. Its child takes the far side, and both keep the border. Gives out how many links that costs, or null if there is no fair border. */
  divide(i, most) {
    const found = this.border(i, most);
    if (!found) return null;
    const child = this.name, gets = this.list(i).filter(j => !found.one.has(j));
    this.near.set(child, new Set());
    for (const j of gets) { this.join(child, j); if (!found.edge.has(j)) this.part(i, j); }
    this.join(i, child);
    this.all.push(child);
    this.name++;
    return found.edge.size + 1;
  }

  /** While the space grows: somebody with a fair border divides. */
  grow() {
    for (let k = 20 * this.all.length + 1000; k--;) {
      const child = this.name;
      let i = this.walk(this.luck.choice(this.all), true);
      if (this.divide(i) !== null) return [i, child];
      i = this.luck.choice(this.all);
      if (this.divide(i) !== null) return [i, child];
    }
    return null;
  }

  /** One agent dies, its links become free tokens, all free tokens go one step, and who can pay for a border divides. */
  turn() {
    const gone = this.whoDies();
    if (gone === null) return null;
    const k = this.all.indexOf(gone);
    this.all[k] = this.all[this.all.length - 1];
    this.all.pop();
    const { heir, lost } = this.die(gone), births = [];
    this.free = this.free.map(p => p === gone ? heir : p);
    for (let n = 0; n < lost; n++) this.free.push(heir);
    this.free = this.free.map(p => this.luck.choice(this.list(p)));
    const has = new Map();
    for (const p of this.free) has.set(p, (has.get(p) || 0) + 1);
    for (let t = 0; t < 60 && this.all.length < this.agents && this.free.length; t++) {
      // Half of the time somebody by chance is asked, half of the time somebody with a free token. Then, half of the time, the turn walks to more links.
      let i = this.luck.random() < 0.5 ? this.luck.choice(this.all) : this.luck.choice(this.free);
      if (this.luck.random() < 0.5) i = this.walk(i, true);
      const reach = [i, ...this.list(i)], child = this.name;
      let most = -1;
      for (const j of reach) most += has.get(j) || 0;
      let cost = this.quick && most < 4 ? null : this.divide(i, most);
      if (cost === null) continue;
      births.push([i, child]);
      for (const j of reach) while (cost && has.get(j)) { has.set(j, has.get(j) - 1); this.free.splice(this.free.indexOf(j), 1); cost--; }
    }
    return { gone, heir, births };
  }

  /** Does an agent stand inside a clean space? Then its neighbours form one closed skin around it, like the triangles of a ball. */
  clean(i) {
    const mine = this.near.get(i), list = this.list(i);
    let links = 0, corners = 0;
    for (const a of list) for (const b of this.near.get(a)) if (a < b && mine.has(b)) {
      let both = 0;
      for (const c of this.near.get(a)) if (mine.has(c) && this.near.get(b).has(c)) both++;
      if (both !== 2) return false;
      links++; corners += both;
    }
    if (!links || list.length - links + corners / 3 !== 2) return false;
    const seen = new Set([list[0]]), wave = [list[0]];
    while (wave.length) for (const k of this.near.get(wave.pop())) if (mine.has(k) && !seen.has(k)) { seen.add(k); wave.push(k); }
    return seen.size === list.length;
  }
}

/**
 * Tokens of three colours on a space. Two of one colour never share a place. Different colours at one place hold together, each pair with strength 1,
 * so a place with all three is full: a packet. Packets on linked places pull each other, and packets two steps apart push each other away.
 */
export class Matter {
  constructor(space, { each, pull = 0.5, push = 0.12, seed = 1 }) {
    this.space = space; this.pull = pull; this.push = push;
    this.luck = new Luck(seed);
    this.has = new Map(space.all.map(i => [i, [-1, -1, -1]]));
    this.at = []; this.colour = [];
    for (let k = 0; k < each * 3; k++) {
      let i;
      do i = this.luck.choice(space.all); while (this.has.get(i)[k % 3] >= 0);
      this.has.get(i)[k % 3] = k;
      this.at.push(i); this.colour.push(k % 3);
    }
  }
  full(i) { const h = this.has.get(i); return h[0] >= 0 && h[1] >= 0 && h[2] >= 0; }

  /** How strongly a packet at `i` is held by the other packets, leaving out `but`. */
  held(i, but = -1) {
    const near = this.space.near, mine = near.get(i);
    let one = 0, two = 0;
    for (const j of mine) if (j !== but && this.full(j)) one++;
    if (this.push) {
      const seen = new Set();
      for (const j of mine) for (const k of near.get(j)) if (k !== i && k !== but && !mine.has(k) && !seen.has(k)) { seen.add(k); if (this.full(k)) two++; }
    }
    return this.push ? this.pull * one - this.push * two : this.pull * one;
  }

  /** One token, or all that stand at its place together, try to go to a neighbouring place. What breaks bonds happens the more seldom the colder it is. */
  step(heat) {
    const luck = this.luck, k = luck.below(this.at.length), i = this.at[k], c = this.colour[k], j = luck.choice(this.space.list(i));
    const here = this.has.get(i), there = this.has.get(j), many = h => (h[0] >= 0) + (h[1] >= 0) + (h[2] >= 0), together = many(here), guests = many(there);
    if (together > 1 && luck.random() < 0.5) {
      if (guests) return;
      const loss = together === 3 ? this.held(i) - this.held(j, i) : 0;
      if (loss <= 0 || luck.random() < Math.exp(-loss / heat)) {
        this.has.set(i, there); this.has.set(j, here);
        for (const x of here) if (x >= 0) this.at[x] = j;
      }
      return;
    }
    if (there[c] >= 0) return;
    let loss = together - 1 - guests;
    if (together === 3) loss += this.held(i);
    if (guests === 2) loss -= this.held(j, i);
    if (loss <= 0 || luck.random() < Math.exp(-loss / heat)) { here[c] = -1; there[c] = k; this.at[k] = j; }
  }

  /** One agent dies and others are born. What stood on the dead one goes to its heir, or as near to it as there is room. A packet stays whole if it can. */
  turn() {
    const luck = this.space.luck;
    this.space.luck = this.luck;
    const done = this.space.turn();
    this.space.luck = luck;
    if (!done) return null;
    for (const [, child] of done.births) this.has.set(child, [-1, -1, -1]);
    const left = this.has.get(done.gone).filter(x => x >= 0);
    this.has.delete(done.gone);
    const settle = group => {
      const seen = new Set([done.heir]);
      let wave = [done.heir];
      while (wave.length) {
        this.luck.shuffle(wave);
        const room = wave.find(j => { const h = this.has.get(j); return group.length > 1 ? h[0] < 0 && h[1] < 0 && h[2] < 0 : h[this.colour[group[0]]] < 0; });
        if (room !== undefined) { for (const x of group) { this.has.get(room)[this.colour[x]] = x; this.at[x] = room; } return true; }
        if (seen.size > 40 && group.length > 1) return false;
        const next = new Set();
        for (const a of wave) for (const j of this.space.near.get(a)) if (!seen.has(j)) next.add(j);
        wave = [...next].sort(up);
        for (const j of wave) seen.add(j);
      }
      return false;
    };
    if (left.length && !(left.length > 1 && settle(left))) for (const x of left) settle([x]);
    return done;
  }

  /** Which packets hang together: for each full place the number of its lump, and the sizes of the lumps, the largest first. */
  lumps() {
    const of = new Map(), sizes = [];
    for (const i of this.space.all) if (this.full(i) && !of.has(i)) {
      const wave = [i];
      let size = 0;
      of.set(i, i);
      while (wave.length) { size++; for (const j of this.space.near.get(wave.pop())) if (!of.has(j) && this.full(j)) { of.set(j, i); wave.push(j); } }
      sizes.push(size);
    }
    return { of, sizes: sizes.sort((a, b) => b - a) };
  }
}
