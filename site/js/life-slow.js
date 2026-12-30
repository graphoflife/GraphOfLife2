// Draws a step of a small world in slow motion, for the page Learn. It is given pictures made by engine/src/life/story.rs: how the world stands
// after each part of a phase, and the way of every token since the picture before. It knows no rules. All stand in space, and in 2D space is flat.

/** Where tokens can be, as the engine counts it. */
export const OUTSIDE = 0, AGENT = 1, GROUND = 2, AIR = 3, LAID = 4, HELD = 5, POT = 6;
const ease = t => t < 0.5 ? 2 * t * t : 1 - 2 * (1 - t) ** 2;
const part = (t, a, b) => Math.max(0, Math.min(1, (t - a) / (b - a)));
export const pair = (a, b) => a < b ? `${a} ${b}` : `${b} ${a}`;
const spotKey = (kind, a, b) => `${kind} ${a} ${b}`;
/** How large an agent is drawn. Who has very much must not cover the others. */
const size = n => { const s = 3.1 * Math.sqrt(Math.max(0, n)); return 11 + 34 * s / (s + 34); };
/** How far the eye stands from the middle, and how long a link likes to be. */
const EYE = 900, LONG = 92;

/** All tokens of a state by where they are. */
export function purses(state) {
  const all = new Map(), put = (kind, a, b, n) => { if (n) all.set(spotKey(kind, a, b), { kind, a, b, n: (all.get(spotKey(kind, a, b))?.n || 0) + n }); };
  for (const [id, tokens, ground] of state.agents) { put(AGENT, id, 0, tokens); put(GROUND, id, 0, ground); }
  for (const [a, b, mine, theirs] of state.links) { put(HELD, a, b, mine); put(HELD, b, a, theirs); }
  for (const [a, n] of state.air) put(AIR, a, 0, n);
  for (const [a, b, n] of state.laid) put(LAID, a, b, n);
  for (const [a, n] of state.pots) put(POT, a, 0, n);
  put(OUTSIDE, 0, 0, state.outside);
  return all;
}

export class LifeSlow {
  constructor(canvas) {
    this.canvas = canvas;
    this.ink = canvas.getContext('2d');
    this.spots = new Map();
    this.view = null;
    this.flat = true;
    this.turned = [0.5, -0.35];
    this.spin = false;
    this.calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.frame = 0;
    this.retheme();
    this.watch = new ResizeObserver(() => this.wake());
    this.watch.observe(canvas);
    let from = null;
    const drag = e => { if (!from || this.flat) return; this.turned = [from.yaw + (e.clientX - from.x) * 0.008, Math.max(-1.5, Math.min(1.5, from.pitch - (e.clientY - from.y) * 0.008))]; this.wake(); };
    canvas.addEventListener('pointerdown', e => { if (this.flat) return; from = { x: e.clientX, y: e.clientY, yaw: this.turned[0], pitch: this.turned[1] }; canvas.setPointerCapture(e.pointerId); });
    canvas.addEventListener('pointermove', drag);
    for (const end of ['pointerup', 'pointercancel']) canvas.addEventListener(end, () => { from = null; });
  }

  retheme() {
    const css = getComputedStyle(document.documentElement), get = n => css.getPropertyValue(n).trim();
    this.c = { stage: get('--stage'), link: get('--ex-edge'), text: get('--text'), muted: get('--muted'), token: get('--ex-rich'), good: get('--ex-good'), lost: get('--ex-lost'), eye: get('--ex-eye'), accent: get('--accent'), panel: get('--panel') };
    this.font = get('--font') || 'monospace';
    this.wake();
  }
  close() { cancelAnimationFrame(this.frame); this.frame = 0; this.shut = true; this.watch.disconnect(); }

  /** Flat, or in space. The agents move there by themselves. */
  shape(flat) {
    this.flat = flat;
    this.canvas.style.cursor = flat ? '' : 'grab';
    this.canvas.style.touchAction = flat ? '' : 'pan-y';
    if (!flat) for (const p of this.spots.values()) p.z ||= 60 * (Math.random() - 0.5);
    this.heat = 1;
    this.wake();
  }

  /** Forgets all places, and lays a first state out on a ring. */
  start(state) {
    this.spots.clear();
    this.view = null;
    const near = new Map(state.agents.map(a => [a[0], []]));
    for (const [a, b] of state.links) { near.get(a).push(b); near.get(b).push(a); }
    const order = [], seen = new Set();
    for (const [root] of near) for (const stack = [root]; stack.length;) { const a = stack.pop(); if (seen.has(a)) continue; seen.add(a); order.push(a); stack.push(...near.get(a)); }
    order.forEach((a, k) => { const w = k / order.length * 2 * Math.PI; this.put(a, 170 * Math.sin(w), -170 * Math.cos(w), this.flat ? 0 : 60 * Math.sin(2.4 * k)); });
    this.was = this.now = { ...state, moves: [], linked: [], cut: [], born: [], minds: [], won: [], walks: [], turns: 1 };
    this.length = 0;
    this.heat = 1;
    this.join();
    for (let k = 0; k < 250; k++) this.push(0.6);
  }
  put(id, x, y, z) { this.spots.set(id, { x, y, z, vx: 0, vy: 0, vz: 0 }); }

  /** Moves from the picture `was` to the picture `now`. `middle`: stakes lie on links, not at places. */
  play(was, now, seconds, { middle = false } = {}, whole = null) {
    this.was = was; this.now = now; this.middle = middle;
    // Where one acts after the other, each needs some time.
    this.length = this.calm ? 0 : seconds * 1000 * Math.min(4, 1 + 0.3 * (now.turns - 1));
    this.began = performance.now();
    this.done = whole;
    this.heat = 1;
    const beside = new Map(now.born.map(b => [b[0], b[1]]));
    for (const a of [...was.agents, ...now.agents]) if (!this.spots.has(a[0])) {
      // Children come out of their parent. After a jump others were never drawn: they start beside somebody they are linked with.
      const l = [...was.links, ...now.links].find(l => l[0] === a[0] && this.spots.has(l[1]) || l[1] === a[0] && this.spots.has(l[0]));
      const p = this.spots.get(beside.get(a[0])) || (l && this.spots.get(l[0] === a[0] ? l[1] : l[0])) || { x: 0, y: 0, z: 0 }, w = a[0] % 628 / 100;
      this.put(a[0], p.x + 45 * Math.cos(w), p.y + 45 * Math.sin(w), this.flat ? 0 : p.z + 30 * Math.sin(3 * w));
    }
    this.join();
    this.wake();
  }
  join() {
    this.alive = [...new Set([...this.was.agents, ...this.now.agents].map(a => a[0]))];
    this.springs = this.now.links;
  }

  /** One small push: links pull, agents keep apart, all lean to the middle. */
  push(heat) {
    const p = this.alive.map(a => this.spots.get(a));
    for (let i = 0; i < p.length; i++) for (let j = i + 1; j < p.length; j++) {
      const dx = p[i].x - p[j].x || 0.1, dy = p[i].y - p[j].y || 0.1, dz = p[i].z - p[j].z, d2 = Math.max(60, dx * dx + dy * dy + dz * dz), f = Math.min(12, 28000 / d2 / Math.sqrt(d2)) * 0.06;
      p[i].vx += dx * f; p[i].vy += dy * f; p[i].vz += dz * f; p[j].vx -= dx * f; p[j].vy -= dy * f; p[j].vz -= dz * f;
    }
    for (const [a, b] of this.springs) {
      const u = this.spots.get(a), v = this.spots.get(b), dx = v.x - u.x, dy = v.y - u.y, dz = v.z - u.z, d = Math.hypot(dx, dy, dz) || 1, f = (d - LONG) / d * 0.05;
      u.vx += dx * f; u.vy += dy * f; u.vz += dz * f; v.vx -= dx * f; v.vy -= dy * f; v.vz -= dz * f;
    }
    for (const q of p) {
      q.vx = (q.vx - q.x * 0.0035) * 0.72; q.vy = (q.vy - q.y * (this.flat ? 0.005 : 0.0035)) * 0.72; q.vz = this.flat ? -q.z * 0.12 : (q.vz - q.z * 0.0035) * 0.72;
      const v = Math.hypot(q.vx, q.vy, q.vz), k = heat * (v > 14 ? 14 / v : 1);
      q.x += q.vx * k; q.y += q.vy * k; q.z += q.vz * k;
    }
  }

  wake() { if (!this.frame && this.now && !this.shut) this.frame = requestAnimationFrame(() => this.tick()); }
  tick() {
    this.frame = 0;
    const t = this.length ? Math.min(1, (performance.now() - this.began) / this.length) : 1;
    if (this.calm) for (let k = 0; k < 120 && this.heat > 0.02; k++) { this.push(this.heat); this.heat *= 0.96; }
    else if (this.heat > 0.02) { this.push(this.heat); if (t === 1) this.heat *= 0.96; }
    if (this.spin && !this.flat) this.turned[0] += 0.004;
    this.draw(t);
    if (t === 1 && this.done) { const done = this.done; this.done = null; done(); }
    if (t < 1 || this.heat > 0.02 || this.moving || this.spin && !this.flat) this.wake();
  }

  /** Everybody as the eye sees it: x, y, how much larger or smaller, and how far. */
  look() {
    const [yaw, pitch] = this.flat ? [0, 0] : this.turned, cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
    this.seen = new Map([...this.spots].map(([a, p]) => {
      const x = p.x * cy + p.z * sy, z = p.z * cy - p.x * sy, y = p.y * cp - z * sp, far = z * cp + p.y * sp, k = this.flat ? 1 : EYE / Math.max(200, EYE + far);
      return [a, { x: x * k, y: y * k, k, far }];
    }));
  }

  draw(t) {
    const { canvas, ink, c, was, now } = this, dpr = Math.min(2, devicePixelRatio || 1), W = canvas.clientWidth, H = canvas.clientHeight;
    if (!W || !H) return;
    if (canvas.width !== Math.round(W * dpr) || canvas.height !== Math.round(H * dpr)) { canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr); }
    this.look();
    const at = a => this.seen.get(a);
    // The camera eases to hold everybody.
    let [x0, x1, y0, y1] = [-150, 150, -110, 110];
    for (const a of this.alive) { const p = at(a); x0 = Math.min(x0, p.x - 48); x1 = Math.max(x1, p.x + 48); y0 = Math.min(y0, p.y - 48); y1 = Math.max(y1, p.y + 48); }
    const want = { x: (x0 + x1) / 2, y: (y0 + y1) / 2, k: Math.min(1.7, W / (x1 - x0), H / (y1 - y0)) }, v = this.view ||= want, step = this.calm ? 1 : 0.1;
    this.moving = Math.abs(want.k - v.k) > 0.002 || Math.hypot(want.x - v.x, want.y - v.y) > 0.4;
    for (const k of ['x', 'y', 'k']) v[k] += (want[k] - v[k]) * step;
    ink.setTransform(1, 0, 0, 1, 0, 0);
    ink.clearRect(0, 0, canvas.width, canvas.height);
    ink.setTransform(dpr * v.k, 0, 0, dpr * v.k, dpr * (W / 2 - v.x * v.k), dpr * (H / 2 - v.y * v.k));
    ink.textAlign = 'center'; ink.textBaseline = 'middle';

    // Each turn has its own window of time.
    const K = Math.max(1, now.turns), of = turn => part(t, 0.04 + 0.9 * turn / K, 0.04 + 0.9 * (turn + 1) / K);
    const before = new Map(was.agents.map(a => [a[0], a])), after = new Map(now.agents.map(a => [a[0], a]));
    const born = new Map(now.born.map(b => [b[0], b])), hue = m => `hsl(${Math.round(m / 2 ** 24 * 360)} 62% 66%)`;

    // How many tokens are where at this moment: those of before, less those that left, and those that arrived.
    const LEAVE = 0.12, ARRIVE = 0.88, held = purses(was);
    for (const [k1, a1, b1, k2, a2, b2, n, turn] of now.moves) {
      const s = of(turn), change = (k, a, b, n) => { const key = spotKey(k, a, b), x = held.get(key); if (x) x.n += n; else held.set(key, { kind: k, a, b, n }); };
      if (s > LEAVE) change(k1, a1, b1, -n);
      if (s >= ARRIVE) change(k2, a2, b2, n);
    }
    const has = (kind, a, b = 0) => held.get(spotKey(kind, a, b))?.n || 0, radius = a => size(has(AGENT, a)) * (at(a)?.k || 1);

    // ---- links: what stays, what is new, what goes
    const gone = new Map(now.cut.map(l => [pair(l[0], l[1]), l[3]])), made = new Map(now.linked.map(l => [pair(l[0], l[1]), l[3]]));
    const old = new Map(was.links.map(l => [pair(l[0], l[1]), l])), fresh = new Map(now.links.map(l => [pair(l[0], l[1]), l]));
    const line = (a, b, colour, wide, alpha, { dash = [], reach = 1 } = {}) => {
      const p = at(a), q = at(b);
      ink.globalAlpha = alpha * (this.flat ? 1 : Math.max(0.35, Math.min(1, (p.k + q.k) / 2 - 0.05))); ink.strokeStyle = colour; ink.lineWidth = wide * (p.k + q.k) / 2; ink.setLineDash(dash);
      ink.beginPath(); ink.moveTo(p.x, p.y); ink.lineTo(p.x + (q.x - p.x) * reach, p.y + (q.y - p.y) * reach); ink.stroke();
      ink.setLineDash([]); ink.globalAlpha = 1;
    };
    const wide = l => 1.6 + Math.log2(l[4] || 1);
    for (const [key, l] of old) {
      if (fresh.has(key)) line(l[0], l[1], c.link, wide(fresh.get(key)), 1);
      else line(l[0], l[1], c.lost, 2.2, 1 - ease(part(of(gone.get(key) ?? 0), 0.4, 1)), { dash: [5, 4] });
    }
    for (const [key, l] of fresh) if (!old.has(key)) { const s = of(made.get(key) ?? 0), k = ease(part(s, now.walks.length ? 0.6 : 0.3, 0.95)); if (k > 0) line(l[0], l[1], c.good, 2.2, 0.95, { reach: k }); }
    // The way out of each agent, where tokens always run the same way.
    for (const [a, , , , way] of now.agents) if (way && way !== a && at(way)) {
      const p = at(a), q = at(way), w = Math.atan2(q.y - p.y, q.x - p.x), x = p.x + (q.x - p.x) * 0.6, y = p.y + (q.y - p.y) * 0.6;
      ink.fillStyle = c.muted; ink.beginPath(); ink.moveTo(x + 6 * Math.cos(w), y + 6 * Math.sin(w)); ink.lineTo(x + 5 * Math.cos(w + 2.4), y + 5 * Math.sin(w + 2.4)); ink.lineTo(x + 5 * Math.cos(w - 2.4), y + 5 * Math.sin(w - 2.4)); ink.fill();
    }

    // ---- where somebody walked
    const steps = new Map();
    for (const w of now.walks) { const key = `${w[0]} ${w[3]}`; if (!steps.has(key)) steps.set(key, []); steps.get(key).push(w); }
    const walkers = [];
    for (const list of steps.values()) list.forEach(([who, from, to, turn], k) => {
      const s = part(of(turn), 0.05 + 0.6 * k / list.length, 0.05 + 0.6 * (k + 1) / list.length), p = at(from), q = at(to), colour = hue((after.get(who) || before.get(who) || [0, 0, 0, 0])[3]);
      if (!s || !p || !q) return;
      ink.strokeStyle = colour; ink.lineWidth = 3; ink.globalAlpha = 0.55; ink.setLineDash([2, 5]);
      ink.beginPath(); ink.moveTo(p.x, p.y); ink.lineTo(p.x + (q.x - p.x) * ease(s), p.y + (q.y - p.y) * ease(s)); ink.stroke();
      ink.setLineDash([]); ink.globalAlpha = 1;
      if (s < 1 || k === list.length - 1) walkers.push({ x: p.x + (q.x - p.x) * ease(s), y: p.y + (q.y - p.y) * ease(s), r: s < 1 ? 9 : radius(to) + 5, colour });
    });

    // ---- agents: the colour is the mind, the number are the tokens. Who is far away comes first, so that others stand before it.
    const minds = new Map(now.minds.map(m => [m[0], m]));
    for (const a of [...this.alive].sort((x, y) => at(y).far - at(x).far)) {
      const p = at(a), b = before.get(a), n = after.get(a), s = born.has(a) ? of(born.get(a)[3]) : 1;
      const grows = b ? 1 : ease(part(s, 0, 0.5)), goes = n ? 0 : ease(part(t, 0.45, 1)), r = radius(a) * grows * (1 - 0.8 * goes);
      if (r < 0.5 || goes === 1) continue;
      const changed = minds.has(a) && of(minds.get(a)[3]) > 0.85;
      ink.globalAlpha = 1 - goes;
      ink.fillStyle = hue((!b || n && (changed || !minds.has(a)) ? n || b : b)[3]);
      ink.strokeStyle = !n ? c.lost : !b ? c.good : c.eye; ink.lineWidth = n && b ? 1.5 : 3;
      ink.beginPath(); ink.arc(p.x, p.y, r, 0, 7); ink.fill(); ink.stroke();
      const tokens = has(AGENT, a);
      ink.fillStyle = c.eye; ink.font = `600 ${(tokens > 99 ? 11 : 13) * p.k}px ${this.font}`;
      if (r > 7) ink.fillText(tokens, p.x, p.y + 0.5);
      ink.globalAlpha = 1;
    }
    for (const w of walkers) { ink.strokeStyle = w.colour; ink.lineWidth = 3; ink.beginPath(); ink.arc(w.x, w.y, w.r, 0, 7); ink.stroke(); }

    // ---- the moves that agents chose, each at its own end of the link
    const choices = now.choices?.length ? now.choices : ['decide', 'decide_in_turn'].includes(now.scene) && was.choices || [], shown = now.choices?.length ? ease(part(t, 0.1, 0.8)) : 1 - 0.5 * t;
    for (const [a, b, move] of choices) {
      const p = at(a), q = at(b);
      if (!p || !q) continue;
      const d = Math.hypot(q.x - p.x, q.y - p.y) || 1, k = Math.min(0.44, (radius(a) + 11) / d), x = p.x + (q.x - p.x) * k, y = p.y + (q.y - p.y) * k;
      ink.globalAlpha = shown; ink.fillStyle = c.panel; ink.strokeStyle = c.accent; ink.lineWidth = 1;
      ink.beginPath(); ink.arc(x, y, 7, 0, 7); ink.fill(); ink.stroke();
      ink.fillStyle = c.text; ink.font = `600 9px ${this.font}`; ink.fillText(move, x, y + 0.5);
      ink.globalAlpha = 1;
    }

    // ---- who won a place, or over a neighbour: a ring in the colour of the winner
    for (const [over, by, , turn] of now.won) {
      const p = at(over), m = before.get(by), s = ease(part(of(turn), 0.55, 0.9));
      if (!p || !m || !s) continue;
      ink.globalAlpha = s; ink.strokeStyle = hue(m[3]); ink.lineWidth = 3.5;
      ink.beginPath(); ink.arc(p.x, p.y, radius(over) + 4.5, 0, 7 * s); ink.stroke();
      ink.globalAlpha = 1;
    }

    // ---- tokens that lie somewhere, and tokens on their way
    const dot = (x, y, n, colour = c.token, alpha = 1, square = false) => {
      const r = 5.5 + 1.3 * Math.sqrt(Math.min(n, 60));
      ink.globalAlpha = alpha; ink.fillStyle = colour; ink.strokeStyle = c.stage; ink.lineWidth = 1.5;
      ink.beginPath(); if (square) ink.rect(x - r, y - r * 0.8, 2 * r, 1.6 * r); else ink.arc(x, y, r, 0, 7); ink.fill(); ink.stroke();
      ink.fillStyle = c.eye; ink.font = `700 9.5px ${this.font}`; ink.fillText(n, x, y + 0.5);
      ink.globalAlpha = 1;
    };
    const along = (a, b, k) => { const p = at(a), q = at(b); return { x: p.x + (q.x - p.x) * k, y: p.y + (q.y - p.y) * k }; };
    /** Where a heap of tokens lies. What is outside of the world has no place of its own: it comes down beside `other`. */
    const heap = (kind, a, b) => {
      const p = at(a), r = p && radius(a);
      if (kind === OUTSIDE || !p) return kind === AIR && !p ? { x: v.x, y: v.y - H / v.k / 2 + 22 } : null;
      if (kind === AGENT) return p;
      if (kind === GROUND) return { x: p.x, y: p.y + r + 9 };
      if (kind === AIR) return { x: p.x + 0.7 * r + 5, y: p.y - 0.7 * r - 6 };
      if (kind === POT) return { x: p.x - 0.7 * r - 8, y: p.y + 0.7 * r + 8 };
      if (!at(b)) return p;
      const d = Math.hypot(at(b).x - p.x, at(b).y - p.y) || 1;
      if (kind === HELD) return along(a, b, Math.min(0.4, (r + 7) / d));
      return along(a, b, this.middle ? 0.4 : Math.max(0.55, 1 - (radius(b) + 10) / d));
    };
    for (const { kind, a, b, n } of held.values()) {
      if (n <= 0 || kind === AGENT || kind === OUTSIDE) continue;
      const p = heap(kind, a, b);
      if (kind === POT) { ink.strokeStyle = c.token; ink.lineWidth = 2; ink.beginPath(); ink.arc(p.x, p.y, 9 + 1.3 * Math.sqrt(n), 0, 7); ink.stroke(); }
      if (p) dot(p.x, p.y, n, c.token, kind === HELD ? 0.8 : 1, kind === GROUND);
    }
    for (const [k1, a1, b1, k2, a2, b2, n, turn] of now.moves) {
      const s = ease(part(of(turn), LEAVE, ARRIVE));
      if (s <= 0 || s >= 1 || of(turn) >= ARRIVE) continue;
      let p = heap(k1, a1, b1), q = heap(k2, a2, b2), alpha = 1;
      if (!p && !q) continue;
      if (!p) { p = { x: q.x, y: q.y - 150 }; alpha = Math.min(1, 3 * s); }
      if (!q) { q = { x: p.x, y: p.y - 150 }; alpha = Math.min(1, 3 * (1 - s)); }
      // A little to one side, so that two who send to each other can both be seen.
      const d = Math.hypot(q.x - p.x, q.y - p.y) || 1, off = k1 === AGENT && k2 === AGENT ? 9 * Math.sin(Math.PI * s) : 0;
      dot(p.x + (q.x - p.x) * s - (q.y - p.y) / d * off, p.y + (q.y - p.y) * s + (q.x - p.x) / d * off, n, c.token, alpha);
    }

    // ---- minds that move in or change
    for (const [who, from, , turn] of now.minds) {
      const s = ease(part(of(turn), 0.1, 0.85)), p = at(from) || at(who), q = at(who), m = after.get(who);
      if (!q || !m || s <= 0 || s >= 1) continue;
      ink.strokeStyle = hue(m[3]); ink.lineWidth = 4;
      ink.beginPath(); ink.arc(p.x + (q.x - p.x) * s, p.y + (q.y - p.y) * s, who === from ? radius(who) + 14 * (1 - s) : 9, 0, 7); ink.stroke();
    }
  }

  /** The agent under a spot of the canvas, if any. */
  pick(x, y) {
    if (!this.view || !this.seen) return null;
    const v = this.view, px = (x - this.canvas.clientWidth / 2) / v.k + v.x, py = (y - this.canvas.clientHeight / 2) / v.k + v.y;
    const near = this.now.agents.filter(a => { const p = this.seen.get(a[0]); return Math.hypot(p.x - px, p.y - py) < size(a[1]) * p.k + 4; }).sort((a, b) => this.seen.get(a[0]).far - this.seen.get(b[0]).far);
    return near[0]?.[0] ?? null;
  }
}
