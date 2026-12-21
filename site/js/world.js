// A living world: the worker plays it, this draws it and says what it holds.
import { Graph, rgb } from './graph.js';

const mix = (a, b, t) => a.map((x, i) => x + (b[i] - x) * t);
export const COLOURS = { wealth: 'Wealth', age: 'Age', mind: 'Mind', links: 'Links', pieces: 'Neighbourhoods' };

export class LiveWorld {
  constructor(canvas, options = {}) {
    this.graph = new Graph(canvas, options);
    this.on = options.on || {};
    this.colour = 'wealth';
    this.linkStrength = options.linkStrength ?? 1;
    this.sizeBy = options.size ?? 1;
    this.focus = null;
    this.retheme();
  }

  retheme() {
    this.inks = { low: rgb('--border-strong'), mid: rgb('--accent'), high: rgb('--gold'), link: rgb('--muted'), stage: rgb('--stage'), hot: rgb('--danger') };
    this.graph.stage = this.inks.stage;
    if (this.last) this.paint();
  }

  open(address, { flat = false, settle } = {}) {
    this.close();
    this.graph.flat = flat;
    this.graph.fitted = false;
    if (flat) this.graph.turn = [0, 0];
    this.focus = null;
    this.worker = new Worker(new URL('./engine-worker.js', import.meta.url), { type: 'module' });
    this.worker.onmessage = ({ data }) => {
      if (data.draw) { this.last = data.draw; this.paint(); this.on.draw?.(data.draw); }
      for (const name of ['opened', 'wrong', 'lives', 'readings', 'jumped', 'state']) if (name in data) this.on[name]?.(data[name], data.step);
      if ('level' in data) this.on.level?.(data);
    };
    this.worker.onerror = e => this.on.wrong?.(e.message || 'The engine could not start.');
    this.worker.postMessage({ open: address, flat, settle });
  }
  tell(message) { this.worker?.postMessage(message); }
  close() { this.worker?.terminate(); this.worker = null; }

  /** Neighbourhoods: agents take the name most of their neighbours have, a few times over. */
  pieces(n, links) {
    const name = Array.from({ length: n }, (_, i) => i), near = Array.from({ length: n }, () => []);
    for (let k = 0; k < links.length; k += 2) { near[links[k]].push(links[k + 1]); near[links[k + 1]].push(links[k]); }
    for (let round = 0; round < 6; round++) for (let i = 0; i < n; i++) {
      const votes = new Map();
      let best = name[i], most = 0;
      for (const j of near[i]) { const v = (votes.get(name[j]) || 0) + 1; votes.set(name[j], v); if (v > most || (v === most && name[j] < best)) { most = v; best = name[j]; } }
      name[i] = best;
    }
    return name;
  }

  paint() {
    const { n, spots, links } = this.last, { low, mid, high, link, hot } = this.inks;
    const at = new Float32Array(n * 3), sizes = new Float32Array(n), inks = new Float32Array(n * 4);
    const by = { wealth: 3, age: 4, links: 6 }[this.colour];
    let top = 1;
    if (by) for (let i = 0; i < n; i++) top = Math.max(top, spots[i * 9 + by]);
    const names = this.colour === 'pieces' ? this.pieces(n, links) : null;
    const hue = h => { const f = k => { const x = (k + h * 12) % 12; return 0.6 - 0.32 * Math.max(-1, Math.min(x - 3, 9 - x, 1)); }; return [f(0), f(8), f(4)]; };
    let near = null;
    if (this.focus !== null) {
      near = new Float32Array(n);
      let who = -1;
      for (let i = 0; i < n; i++) if (spots[i * 9 + 8] === this.focus) { near[i] = 1; who = i; }
      if (who < 0) { this.focus = null; near = null; } else for (const v of [0.8, 0.5]) {
        const add = [];
        for (let k = 0; k < links.length; k += 2) { const [a, b] = [links[k], links[k + 1]]; if (near[a] > v && !near[b]) add.push(b); if (near[b] > v && !near[a]) add.push(a); }
        for (const i of add) near[i] = v;
      }
    }
    for (let i = 0; i < n; i++) {
      const o = i * 9;
      at.set([spots[o], spots[o + 1], spots[o + 2]], i * 3);
      sizes[i] = (0.55 + 0.42 * Math.sqrt(spots[o + 3])) * this.sizeBy;
      let c;
      if (names) c = hue((names[i] * 0.61803398875) % 1);
      else if (this.colour === 'mind') c = hue(spots[o + 7]);
      else { const t = Math.log1p(spots[o + by]) / Math.log1p(top); c = t < 0.5 ? mix(low, mid, t * 2) : mix(mid, high, t * 2 - 1); }
      const a = near ? (near[i] ? 1 : 0.07) : 1;
      inks.set([...(near?.[i] === 1 ? hot : c), a], i * 4);
    }
    const m = links.length / 2, tints = new Float32Array(m * 4);
    const strength = Math.min(0.55, 0.9 / Math.log10(m + 10)) * this.linkStrength;
    for (let k = 0; k < m; k++) {
      const lit = near && near[links[2 * k]] && near[links[2 * k + 1]];
      tints.set([...link, near ? (lit ? 0.7 : 0.03) : strength], k * 4);
    }
    this.graph.set(at, sizes, inks, links, tints);
  }

  pickAt(i) { this.focus = i < 0 ? null : this.last.spots[i * 9 + 8]; this.paint(); return i < 0 ? null : this.about(i); }
  about(i) { const o = i * 9, s = this.last.spots; return { tokens: s[o + 3], age: s[o + 4], mindAge: s[o + 5], links: s[o + 6] }; }
}
