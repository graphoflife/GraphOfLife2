// A living world: the worker plays it, this draws it and says what it holds.
import { Graph } from './graph.js';
import { look, hues } from './looks.js';
import { loops } from './loops.js';

export const COLOURS = { wealth: 'Wealth', age: 'Age', mind: 'Mind', links: 'Links', loops: 'Loops', pieces: 'Neighbourhoods', trades: 'Trades' };
/** Numbers the engine gives for each agent: where it is (3), tokens, age, age of its mind, links, mind, place, trade. */
const EACH = 10;
/** What stands at the two ends of the colours. Colours without an order have none. */
export const ENDS = { wealth: ['fewest tokens', 'the most'], age: ['the youngest', 'the oldest'], links: ['fewest links', 'the most'], trades: ['one trade', 'the other'], loops: ['in no loop', 'in many'] };
export const MEANS = {
  wealth: 'The room a ball takes up shows its tokens too.',
  age: 'Counted in steps since birth.',
  mind: 'The same colour means the same answers.',
  links: 'How many neighbours an agent has.',
  loops: 'A link’s colour says in how many loops of three or four links it is, beside the other links. The first colour means it is in no loop at all, so cutting it would split the network. An agent has the average colour of its links.',
  trades: 'What one trade loses is food only for the other one, so neither can live alone.',
  pieces: 'Agents with the same colour are more linked with each other than with the rest.',
};

/** Where on the colours of a look the two trades stand. */
export const TRADE = [70, 250];

export class LiveWorld {
  constructor(canvas, options = {}) {
    this.graph = new Graph(canvas, options);
    this.on = options.on || {};
    this.colour = 'wealth';
    this.linkStrength = options.linkStrength ?? 1;
    this.sizeBy = options.size ?? 1;
    this.wearing = 'page';
    this.focus = null;
    /** Which program plays: the worker of the old engine, or life-worker.js. */
    this.engine = options.engine || './engine-worker.js';
    this.retheme();
  }

  /** Puts on a look from looks.js, or the colours of the page. */
  retheme(key = this.wearing) {
    this.wearing = key;
    this.look = look(key);
    this.hues = hues(this.look.light);
    this.graph.dress(this.look);
    if (this.last) this.paint();
  }

  open(address, { flat = false, settle } = {}) {
    this.close();
    this.graph.flat = flat;
    this.graph.fitted = false;
    this.graph.turn = flat ? [0, 0] : this.graph.turn[0] || this.graph.turn[1] ? this.graph.turn : [0.5, 0.35];
    this.graph.slide = [0, 0];
    this.focus = null; this.last = null; this.drawn = undefined;
    this.worker = new Worker(new URL(this.engine, import.meta.url), { type: 'module' });
    this.worker.onmessage = ({ data }) => {
      if (data.draw) { this.last = data.draw; this.paint(); this.on.draw?.(data.draw); }
      for (const name of ['opened', 'wrong', 'lives', 'readings', 'jumped', 'state', 'heavy', 'program', 'net']) if (name in data) this.on[name]?.(data[name], name === 'opened' ? data.settings : data.step, data);
      if ('level' in data) this.on.level?.(data);
    };
    this.worker.onerror = e => this.on.wrong?.(e.message || 'The engine could not start.');
    this.worker.postMessage({ open: address, flat, settle });
  }
  tell(message) { this.worker?.postMessage(message); }
  close() { this.worker?.terminate(); this.worker = null; }

  /** Neighbourhoods: agents take the name most of their neighbours have, a few times over. A name is the place of an agent, so it stays while that agent lives. */
  pieces(n, links, spots) {
    const at = new Uint32Array(n + 1), to = new Uint32Array(links.length), name = new Uint32Array(n), votes = new Uint32Array(n);
    for (const i of links) at[i + 1]++;
    for (let i = 0; i < n; i++) { at[i + 1] += at[i]; name[i] = i; }
    const next = at.slice();
    for (let k = 0; k < links.length; k += 2) { to[next[links[k]]++] = links[k + 1]; to[next[links[k + 1]]++] = links[k]; }
    for (let round = 0; round < 6; round++) for (let i = 0; i < n; i++) {
      let best = name[i], most = 0;
      for (let x = at[i]; x < at[i + 1]; x++) { const j = name[to[x]], v = ++votes[j]; if (v > most || (v === most && spots[j * EACH + 8] < spots[best * EACH + 8])) { most = v; best = j; } }
      for (let x = at[i]; x < at[i + 1]; x++) votes[name[to[x]]] = 0;
      name[i] = best;
    }
    return name;
  }

  /** For every link 0 when it is in no loop, else up to 1 by how many links are in fewer loops; for every agent the average of its links. */
  loops(n, links) {
    const count = loops(n, links), m = count.length, link = new Float32Array(m), agent = new Float32Array(n), ends = new Uint32Array(n);
    const sorted = count.filter(c => c >= 0).sort(), within = sorted.length, place = new Map();
    for (let i = 0, j; i < within; i = j) { for (j = i; j < within && sorted[j] === sorted[i];) j++; place.set(sorted[i], 0.15 + 0.85 * (i + j) / 2 / within); }
    for (let k = 0; k < m; k++) {
      link[k] = place.get(count[k]) || 0;
      for (const i of [links[2 * k], links[2 * k + 1]]) { agent[i] += link[k]; ends[i]++; }
    }
    for (let i = 0; i < n; i++) if (ends[i]) agent[i] /= ends[i];
    return { link, agent, half: sorted[within >> 1] || 0, top: sorted[within - 1] || 0, share: m ? within / m : 0 };
  }

  paint() {
    const { n, spots, links, widths, step } = this.last, { ramp, hot } = this.look, m = links.length / 2;
    const at = new Float32Array(n * 4), inks = new Uint8Array(n * 4), ids = new Uint32Array(n), fresh = new Uint8Array(n);
    // Who is younger than the last picture was born since. Colours alone may change too, and then nobody is new.
    const since = this.drawn === undefined ? 0 : step - this.drawn;
    this.drawn = step;
    const by = { wealth: 3, age: 4, links: 6 }[this.colour];
    // From the least to the most there is, by doublings.
    let least = Infinity, top = 0;
    if (by) for (let i = 0; i < n; i++) { const v = spots[i * EACH + by]; if (v > top) top = v; if (v < least) least = v; }
    const from0 = Math.log1p(by ? least : 0), share = 255 / Math.max(0.7, Math.log1p(top) - from0);
    const rings = this.rings = this.colour === 'loops' ? this.loops(n, links) : null;
    const trades = this.colour === 'trades', names = this.colour === 'pieces' ? this.pieces(n, links, spots) : null;
    const wheel = names || this.colour === 'mind', from = wheel ? this.hues : ramp;
    let near = null;
    if (this.focus !== null) {
      near = new Uint8Array(n);
      let who = -1;
      for (let i = 0; i < n; i++) if (spots[i * EACH + 8] === this.focus) { near[i] = 3; who = i; }
      if (who < 0) { this.focus = null; near = null; } else for (const v of [2, 1]) {
        const add = [];
        for (let k = 0; k < links.length; k += 2) { const a = links[k], b = links[k + 1]; if (near[a] > v && !near[b]) add.push(b); if (near[b] > v && !near[a]) add.push(a); }
        for (const i of add) near[i] = v;
      }
    }
    for (let i = 0; i < n; i++) {
      const o = i * EACH, q = i * 4;
      at[q] = spots[o]; at[q + 1] = spots[o + 1]; at[q + 2] = spots[o + 2];
      at[q + 3] = (0.55 + 0.56 * Math.cbrt(spots[o + 3])) * this.sizeBy * (near ? [1, 1.15, 1.4, 2.4][near[i]] : 1);
      ids[i] = spots[o + 8];
      fresh[i] = spots[o + 4] < since ? 1 : 0;
      // The golden ratio spreads names over the wheel.
      const c = 3 * (names ? (spots[names[i] * EACH + 8] * 0.61803398875 % 1) * 256 | 0 : wheel ? Math.min(255, spots[o + 7] * 256 | 0) : Math.round(trades ? TRADE[spots[o + 9]] : rings ? rings.agent[i] * 255 : (Math.log1p(spots[o + by]) - from0) * share));
      const it = near?.[i] === 3;
      inks[q] = it ? hot[0] : from[c]; inks[q + 1] = it ? hot[1] : from[c + 1]; inks[q + 2] = it ? hot[2] : from[c + 2];
      inks[q + 3] = near && !near[i] ? 34 : 255;
    }
    const strength = Math.min(0.75, 1.75 / Math.log10(m + 10)) * this.linkStrength;
    this.graph.strength = Math.min(1, strength);
    let tints = null;
    if (rings || near) {
      tints = new Uint8Array(m * 4);
      const alpha = Math.min(230, strength * (rings ? 1.8 : 1) * 255);
      for (let k = 0; k < m; k++) {
        const a = links[2 * k], b = links[2 * k + 1], lit = near && near[a] && near[b];
        if (rings) { const c = 3 * Math.round(rings.link[k] * 255); tints[k * 4] = ramp[c]; tints[k * 4 + 1] = ramp[c + 1]; tints[k * 4 + 2] = ramp[c + 2]; }
        else for (let c = 0; c < 3; c++) tints[k * 4 + c] = (inks[a * 4 + c] + inks[b * 4 + c]) >> 1;
        tints[k * 4 + 3] = near ? (lit ? 235 : 14) : alpha;
      }
    }
    // A vein four times as wide is drawn twice as thick.
    const thick = widths && Float32Array.from(widths, w => 1.4 * Math.sqrt(w));
    this.graph.set({ spots: at, inks, links, linkInks: tints, thick, ids, fresh });
  }

  pickAt(i) { this.focus = i < 0 ? null : this.last.spots[i * EACH + 8]; this.paint(); return i < 0 ? null : this.about(i); }
  about(i) { const o = i * EACH, s = this.last.spots; return { tokens: s[o + 3], age: s[o + 4], mindAge: s[o + 5], links: s[o + 6], trade: s[o + 9] }; }
}
