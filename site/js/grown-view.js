// Draws one graph on the pages 3DWorldGen and Cousin: in its box, or laid out from its links alone.
import { Graph } from './graph.js';
import { look, hues } from './looks.js';

/** A graph is drawn so large. The camera finds it at any size, but balls and links have a fitting width at this one. */
const WIDE = 60;
/** More links than this are not all drawn. */
const MOST = 1_200_000;
/** Graphs with more nodes are only shown in their box: to lay them out from their links would take the browser too long. */
export const LARGEST = 150_000;
/** For so many pictures a layout goes on. Then it rests. */
export const ROUNDS = 450;

/** The graph in three dimensions. With `loose` its nodes stand where their links pull them, else where they are in the box, which is then drawn too. */
export class GrownView {
  constructor(canvas, need, loose = false) { this.loose = loose; this.places = null; this.graph = new Graph(canvas); this.need = need; this.colour = 'links'; this.ends = null; this.across = true; this.focus = -1; this.wearing = 'page'; this.retheme(); }
  retheme(key = this.wearing) { this.wearing = key; this.look = look(key); this.hues = hues(this.look.light); this.graph.dress(this.look); if (this.last) this.paint(); }

  show(g, places = null) {
    this.places = places;
    if (this.loose) this.graph.fitted = false;
    // The camera goes along at once only if the box changed its shape.
    if (g.facts.depth !== this.last?.facts.depth) this.graph.fitted = false;
    this.last = g; this.rings = null; this.crowds = null; this.groups = null; this.focus = -1;
    this.paint();
  }
  /** Only the places changed. */
  move(places) {
    this.places = places;
    if (!this.loose) return;
    const at = this.drawn.spots.slice();
    for (let i = 0; i < this.last.n; i++) for (let c = 0; c < 3; c++) at[i * 4 + c] = places[i * 3 + c];
    this.graph.set(this.drawn = { ...this.drawn, spots: at });
  }
  /** What the worker worked out for a colour. */
  take({ rings, crowds, groups }) { if (rings) this.rings = rings; if (crowds) this.crowds = crowds; if (groups) this.groups = groups; this.paint(); }

  /** The name of the piece of each point, the largest first, and how large each is. */
  pieces({ n, links } = this.last) {
    const up = Uint32Array.from({ length: n }, (_, i) => i), top = i => { while (up[i] !== i) i = up[i] = up[up[i]]; return i; };
    for (let k = 0; k < links.length; k += 2) { const a = top(links[k]), b = top(links[k + 1]); if (a !== b) up[Math.max(a, b)] = Math.min(a, b); }
    const size = new Uint32Array(n);
    for (let i = 0; i < n; i++) size[top(i)]++;
    const order = [...size.keys()].filter(i => size[i]).sort((a, b) => size[b] - size[a] || a - b), rank = new Uint32Array(n);
    order.forEach((i, k) => { rank[i] = k; });
    return { of: Uint32Array.from({ length: n }, (_, i) => rank[top(i)]), size: order.map(i => size[i]) };
  }

  paint() {
    const { n, spots, links, facts: { depth } } = this.last, { ramp, hot, link: tone, light, outer } = this.look;
    if (this.colour === 'loops' && !this.rings || this.colour === 'crowds' && !this.crowds || this.colour === 'groups' && !this.groups) this.need(this.colour);
    const rings = this.colour === 'loops' ? this.rings : null, pieces = this.colour === 'pieces' ? this.pieces() : null;
    // Between 0 and 1 for every point, by doublings.
    const value = this.colour === 'crowds' && this.crowds ? i => Math.log1p(4 * this.crowds[i]) : i => Math.log1p(spots[i * 5 + 3]);
    let least = Infinity, most = -Infinity;
    for (let i = 0; i < n; i++) { const v = value(i); if (v < least) least = v; if (v > most) most = v; }
    // Two graphs beside each other are coloured by one scale.
    if (this.ends && this.colour === 'links') [least, most] = this.ends.map(Math.log1p);
    const share = 1 / Math.max(0.7, most - least);
    const side = [1, 1, depth], { loose, places } = this, place = loose ? (i, k) => places[i * 3 + k] : (i, k) => (spots[i * 5 + k] - side[k] / 2) * WIDE;

    let near = null;
    if (this.focus >= 0 && this.focus < n) {
      near = new Uint8Array(n); near[this.focus] = 3;
      for (let k = 0; k < links.length; k += 2) { if (links[k] === this.focus) near[links[k + 1]] = 2; if (links[k + 1] === this.focus) near[links[k]] = 2; }
    }
    const every = Math.ceil(links.length / 2 / MOST);
    this.leftOut = every;
    // A link that goes over an edge is drawn as two short ends: from each of its points to where it leaves the box.
    const lines = [], ends = [];
    for (let k = 0; k < links.length; k += 2 * every) {
      const a = links[k], b = links[k + 1];
      if (loose) { lines.push(a, b, k / 2); continue; }
      const hop = [0, 1, 2].map(c => { const d = spots[b * 5 + c] - spots[a * 5 + c]; return Math.abs(d) > side[c] / 2 ? -Math.sign(d) * side[c] : 0; });
      if (!hop[0] && !hop[1] && !hop[2]) { lines.push(a, b, k / 2); continue; }
      if (!this.across) continue;
      for (const [from, to, sign] of [[a, b, 1], [b, a, -1]]) {
        let far = 1;
        const way = [0, 1, 2].map(c => spots[to * 5 + c] + sign * hop[c] - spots[from * 5 + c]);
        for (let c = 0; c < 3; c++) if (way[c]) far = Math.min(far, ((way[c] > 0 ? side[c] : 0) - spots[from * 5 + c]) / way[c]);
        lines.push(from, n + 8 + ends.length, k / 2);
        ends.push([from, [0, 1, 2].map(c => (spots[from * 5 + c] + way[c] * Math.max(0, far) - side[c] / 2) * WIDE)]);
      }
    }
    const corners = loose ? [] : [...Array(8).keys()].map(k => [k & 1, k >> 1 & 1, k >> 2].map((v, c) => (v - 0.5) * side[c] * WIDE)), frame = [];
    if (!loose) for (let k = 0; k < 8; k++) for (const bit of [1, 2, 4]) if (!(k & bit)) frame.push(n + k, n + (k | bit));

    const all = n + corners.length + ends.length, m = lines.length / 3, at = new Float32Array(all * 4), inks = new Uint8Array(all * 4).fill(255);
    const flat = outer.map(Math.round), faint = [0, 1, 2].map(c => Math.round(tone[c]));
    for (let i = 0; i < n; i++) {
      for (let c = 0; c < 3; c++) at[i * 4 + c] = place(i, c);
      at[i * 4 + 3] = (0.75 + 0.35 * Math.cbrt(spots[i * 5 + 3])) * (near ? [0.8, 1, 1.3, 2.2][near[i]] : 1);
      const v = rings ? rings.agent[i] : (value(i) - least) * share, c = 3 * Math.round(Math.min(1, v) * 255);
      let ink = ramp.subarray(c, c + 3);
      if (pieces) { const p = pieces.of[i], h = 3 * Math.floor((0.42 + p * 0.61803398875) % 1 * 256); ink = pieces.size[p] > 1 ? this.hues.subarray(h, h + 3) : faint; }
      if (this.colour === 'groups' && this.groups) { const h = 3 * Math.floor(this.groups[i] * 0.61803398875 % 1 * 256); ink = this.hues.subarray(h, h + 3); }
      if (near?.[i] === 3) ink = hot;
      inks.set(ink, i * 4);
      if (near && !near[i]) inks[i * 4 + 3] = 40;
    }
    // Corners of the box and ends at the edge are no points. They take no room and the colour of what lies behind.
    corners.forEach((p, k) => { at.set(p, (n + k) * 4); inks.set(flat, (n + k) * 4); });
    ends.forEach(([, p], k) => { at.set(p, (n + 8 + k) * 4); inks.set(flat, (n + 8 + k) * 4); });

    const whole = m + frame.length / 2, pairs = new Uint32Array(whole * 2), tints = new Uint8Array(whole * 4), thick = new Float32Array(whole).fill(1);
    const strength = Math.min(0.75, 1.75 / Math.log10(m + 10)) * 255;
    for (let k = 0; k < m; k++) {
      const a = lines[3 * k], b = lines[3 * k + 1], ghost = b >= n ? ends[b - n - 8][0] : -1, other = ghost >= 0 ? ghost : b;
      pairs[2 * k] = a; pairs[2 * k + 1] = b;
      const c3 = rings ? 3 * Math.round(rings.link[lines[3 * k + 2]] * 255) : 0;
      for (let c = 0; c < 3; c++) tints[4 * k + c] = rings ? ramp[c3 + c] : tone[c] * 0.45 + (inks[a * 4 + c] + inks[other * 4 + c]) / 2 * 0.55;
      const lit = near && (near[a] === 3 || near[other] === 3 || ghost < 0 && near[a] && near[b]);
      tints[4 * k + 3] = near ? (lit ? 235 : 14) : Math.min(230, strength * (rings ? 1.8 : 1) * (ghost >= 0 ? 0.6 : 1));
    }
    frame.forEach((i, k) => { pairs[2 * m + k] = i; });
    for (let k = m; k < whole; k++) { tints.set([...faint, light ? 150 : 120], 4 * k); thick[k] = 0.8; }
    // With names the nodes glide from one place to the next.
    this.drawn = { spots: at, inks, links: pairs, linkInks: tints, thick, ids: loose ? Uint32Array.from({ length: n }, (_, i) => i) : null };
    this.graph.set(this.drawn);
  }
  /** Shows the same graph from its links alone, or in its box. */
  stand(loose) { if (this.loose === loose) return; this.loose = loose; this.graph.fitted = false; if (this.last) this.paint(); }
  pick(i) { this.focus = i >= 0 && i < this.last.n ? i : -1; this.paint(); return this.focus; }
}

/** Follows a graph that is laid out from its links, picture by picture, while `goes` says yes. `relax` asks the worker for the next places. */
export async function settle(view, relax, goes) {
  for (let k = 0; k < ROUNDS && goes(); k++) {
    const { places } = await relax();
    if (!places) break;
    if (goes()) view.move(places);
    await new Promise(requestAnimationFrame);
  }
}
