// Draws one part of a step in slow motion. It is given what the engine recorded:
// the agents and links after each part, and every token that moved.

const PAID = 0, STAKED = 1, TO_GROUND = 2, MIND = 3, BIRTH = 4, RAIN = 5, TAKEN_IN = 6, FOOD = 7;
const ease = t => t < 0.5 ? 2 * t * t : 1 - 2 * (1 - t) ** 2;
const part = (t, a, b) => Math.max(0, Math.min(1, (t - a) / (b - a)));
const pair = (a, b) => a < b ? `${a} ${b}` : `${b} ${a}`;

export class Slow {
  constructor(canvas) {
    this.canvas = canvas;
    this.ink = canvas.getContext('2d');
    this.spots = new Map();
    this.view = null;
    this.calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.frame = 0;
    this.retheme();
    this.watch = new ResizeObserver(() => this.wake());
    this.watch.observe(canvas);
  }

  retheme() {
    const css = getComputedStyle(document.documentElement), get = n => css.getPropertyValue(n).trim();
    this.c = { stage: get('--stage'), link: get('--ex-edge'), text: get('--text'), muted: get('--muted'), token: get('--ex-rich'), good: get('--ex-good'), lost: get('--ex-lost'), eye: get('--ex-eye'), accent: get('--accent'), panel: get('--panel') };
    this.font = get('--font') || 'monospace';
    this.wake();
  }

  close() { cancelAnimationFrame(this.frame); this.frame = 0; this.watch.disconnect(); }

  /** Forgets the places, and lays a first picture out on a ring. */
  start(picture) {
    this.spots.clear();
    this.view = null;
    const near = new Map(picture.agents.map(a => [a[0], []]));
    for (const [a, b] of picture.links) { near.get(a).push(b); near.get(b).push(a); }
    const order = [], seen = new Set();
    for (const [root] of near) for (const stack = [root]; stack.length;) { const a = stack.pop(); if (seen.has(a)) continue; seen.add(a); order.push(a); stack.push(...near.get(a)); }
    order.forEach((a, k) => { const w = k / order.length * 2 * Math.PI; this.spots.set(a, { x: 170 * Math.sin(w), y: -170 * Math.cos(w), vx: 0, vy: 0 }); });
    this.now = this.was = picture;
    this.show = { part: '' };
    this.join();
    for (let k = 0; k < 200; k++) this.push(0.6);
  }

  /** Plays from one picture to the next. `kind` says what is contested and which part this is. */
  play(was, now, kind, seconds, whole) {
    this.was = was; this.now = now; this.kind = kind;
    this.length = this.calm ? 0 : seconds * 1000;
    this.began = performance.now();
    this.done = whole;
    this.heat = 1;
    for (const m of now.moves) if (m[3] === BIRTH && !this.spots.has(m[1])) {
      const p = this.spots.get(m[0]) || { x: 0, y: 0 }, w = (m[1] % 628) / 100;
      this.spots.set(m[1], { x: p.x + 8 * Math.cos(w), y: p.y + 8 * Math.sin(w), vx: 0, vy: 0 });
    }
    // After a jump there are agents never drawn before: they start beside somebody they are linked to.
    for (const a of [...was.agents, ...now.agents]) if (!this.spots.has(a[0])) {
      const l = [...was.links, ...now.links].find(l => (l[0] === a[0] && this.spots.has(l[1])) || (l[1] === a[0] && this.spots.has(l[0])));
      const p = l ? this.spots.get(l[0] === a[0] ? l[1] : l[0]) : { x: 0, y: 0 }, w = (a[0] % 628) / 100;
      this.spots.set(a[0], { x: p.x + 50 * Math.cos(w), y: p.y + 50 * Math.sin(w), vx: 0, vy: 0 });
    }
    this.join();
    this.wake();
  }

  join() {
    this.alive = [...new Set([...this.was.agents, ...this.now.agents].map(a => a[0]))];
    this.springs = this.now.links.map(l => [l[0], l[1]]);
  }

  /** One small push: links pull, agents keep apart, everything leans to the middle. */
  push(heat) {
    const p = this.alive.map(a => this.spots.get(a)), room = 7000;
    for (let i = 0; i < p.length; i++) for (let j = i + 1; j < p.length; j++) {
      const dx = p[i].x - p[j].x || 0.1, dy = p[i].y - p[j].y || 0.1, d2 = Math.max(60, dx * dx + dy * dy), f = Math.min(12, room / d2 / Math.sqrt(d2) * 4);
      p[i].vx += dx * f * 0.06; p[i].vy += dy * f * 0.06; p[j].vx -= dx * f * 0.06; p[j].vy -= dy * f * 0.06;
    }
    for (const [a, b] of this.springs) {
      const u = this.spots.get(a), v = this.spots.get(b);
      const dx = v.x - u.x, dy = v.y - u.y, d = Math.hypot(dx, dy) || 1, f = (d - 92) / d * 0.05;
      u.vx += dx * f; u.vy += dy * f; v.vx -= dx * f; v.vy -= dy * f;
    }
    for (const q of p) { q.vx -= q.x * 0.0035; q.vy -= q.y * 0.005; q.vx *= 0.72; q.vy *= 0.72; const v = Math.hypot(q.vx, q.vy), k = heat * (v > 14 ? 14 / v : 1); q.x += q.vx * k; q.y += q.vy * k; }
  }

  wake() { if (!this.frame && this.now) this.frame = requestAnimationFrame(() => this.tick()); }

  tick() {
    this.frame = 0;
    const t = this.length ? Math.min(1, (performance.now() - this.began) / this.length) : 1;
    if (this.calm) { for (let k = 0; k < 120 && this.heat > 0.02; k++) { this.push(this.heat); this.heat *= 0.96; } }
    else if (this.heat > 0.02) { this.push(this.heat); if (t === 1) this.heat *= 0.96; }
    this.draw(t);
    if (t === 1 && this.done) { const done = this.done; this.done = null; done(); }
    if (t < 1 || this.heat > 0.02 || this.moving) this.wake();
  }

  draw(t) {
    const { canvas, ink, c, was, now, kind = {} } = this, dpr = Math.min(2, devicePixelRatio || 1);
    const W = canvas.clientWidth, H = canvas.clientHeight;
    if (!W || !H) return;
    if (canvas.width !== Math.round(W * dpr) || canvas.height !== Math.round(H * dpr)) { canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr); }
    // The camera eases to hold everybody.
    let [x0, x1, y0, y1] = [-150, 150, -110, 110];
    for (const a of this.alive) { const p = this.spots.get(a); x0 = Math.min(x0, p.x - 45); x1 = Math.max(x1, p.x + 45); y0 = Math.min(y0, p.y - 45); y1 = Math.max(y1, p.y + 45); }
    const want = { x: (x0 + x1) / 2, y: (y0 + y1) / 2, k: Math.min(1.7, W / (x1 - x0), H / (y1 - y0)) };
    const v = this.view ||= want, step = this.calm ? 1 : 0.1;
    this.moving = Math.abs(want.k - v.k) > 0.002 || Math.hypot(want.x - v.x, want.y - v.y) > 0.4;
    for (const k of ['x', 'y', 'k']) v[k] += (want[k] - v[k]) * step;
    ink.setTransform(dpr * v.k, 0, 0, dpr * v.k, dpr * (W / 2 - v.x * v.k), dpr * (H / 2 - v.y * v.k));
    ink.clearRect(v.x - W / v.k, v.y - H / v.k, 2 * W / v.k, 2 * H / v.k);
    ink.textAlign = 'center'; ink.textBaseline = 'middle';

    const before = new Map(was.agents.map(a => [a[0], a])), after = new Map(now.agents.map(a => [a[0], a]));
    const spot = a => this.spots.get(a), taken = new Map(now.moves.filter(m => m[3] === TAKEN_IN).map(m => [m[0], m[1]]));
    const size = n => 11 + 3.1 * Math.sqrt(n), radius = new Map();
    const e = ease(part(t, 0.1, 0.9)), end = ease(part(t, 0.72, 1));
    for (const a of this.alive) { const n = before.get(a)?.[1] ?? 0, m = after.get(a)?.[1] ?? 0; radius.set(a, size(n + (m - n) * end)); }
    const place = a => { const p = spot(a), to = taken.get(a); if (!to || !spot(to)) return p; const q = spot(to), k = ease(part(t, 0.45, 1)); return { x: p.x + (q.x - p.x) * k, y: p.y + (q.y - p.y) * k }; };

    // Links: what stays, what is new, what goes.
    const old = new Map(was.links.map(l => [pair(l[0], l[1]), l])), fresh = new Map(now.links.map(l => [pair(l[0], l[1]), l]));
    const line = (a, b, colour, width, alpha, dash = [], reach = 1) => {
      const p = place(a), q = place(b);
      ink.globalAlpha = alpha; ink.strokeStyle = colour; ink.lineWidth = width; ink.setLineDash(dash);
      ink.beginPath(); ink.moveTo(p.x, p.y); ink.lineTo(p.x + (q.x - p.x) * reach, p.y + (q.y - p.y) * reach); ink.stroke();
      ink.setLineDash([]); ink.globalAlpha = 1;
    };
    for (const [key, l] of old) {
      if (fresh.has(key)) line(l[0], l[1], c.link, 1.6, 1);
      else line(l[0], l[1], c.lost, 2.2, 1 - ease(part(t, 0.4, 1)), [5, 4]);
    }
    for (const [key, l] of fresh) if (!old.has(key)) { const k = ease(part(t, 0.25, 0.8)); if (k > 0) line(l[0], l[1], c.good, 2.2, t === 1 ? 0.95 : k, [], k); }

    // What everybody means to do to each neighbour, written at its end of the link.
    const marks = kind.fights && (now.part === 'look' || now.part === 'stake' || (now.part === 'settle' && kind.contest === 1)) ? now.links : [];
    const shown = now.part === 'look' ? ease(part(t, kind.signals ? 0.4 : 0.1, 0.9)) : 1 - (now.part === 'stake' ? 0.4 : 0.2) * t;
    for (const l of marks) for (const [a, b, did] of [[l[0], l[1], l[2]], [l[1], l[0], l[3]]]) {
      const p = place(a), q = place(b), d = Math.hypot(q.x - p.x, q.y - p.y) || 1, k = Math.min(0.46, (radius.get(a) + 11) / d);
      const x = p.x + (q.x - p.x) * k, y = p.y + (q.y - p.y) * k;
      ink.globalAlpha = shown * (kind.contest > 1 && did === 0 ? 0.55 : 1);
      ink.fillStyle = c.panel; ink.strokeStyle = kind.contest > 1 && did === 0 ? c.muted : c.accent; ink.lineWidth = 1;
      ink.beginPath(); ink.arc(x, y, 7, 0, 7); ink.fill(); ink.stroke();
      ink.fillStyle = c.text; ink.font = `600 9px ${this.font}`; ink.fillText(did, x, y + 0.5);
      ink.globalAlpha = 1;
    }

    // Agents. A colour is a kind of mind; the number is its tokens.
    for (const a of this.alive) {
      const p = place(a), b = before.get(a), n = after.get(a), one = n || b;
      const born = !b, gone = !n, r = radius.get(a) * (born ? ease(part(t, 0, 0.5)) : gone ? 1 - 0.8 * ease(part(t, 0.5, 1)) : 1);
      if (gone && t === 1) continue;
      const hue = k => `hsl(${k[5] % 360} 62% 66%)`;
      const moves_in = now.moves.some(m => m[3] === MIND && m[1] === a), turned = b && n && b[5] !== n[5] && (!moves_in || t > 0.85);
      ink.globalAlpha = gone ? 1 - ease(part(t, 0.5, 1)) : 1;
      ink.fillStyle = hue(turned || !b ? one : b); ink.strokeStyle = gone ? c.lost : born ? c.good : c.eye; ink.lineWidth = gone || born ? 3 : 1.5;
      ink.beginPath(); ink.arc(p.x, p.y, Math.max(0.5, r), 0, 7); ink.fill(); ink.stroke();
      const tokens = t < 0.8 && b ? b[1] : (n ? n[1] : 0);
      ink.fillStyle = c.eye; ink.font = `600 ${tokens > 99 ? 11 : 13}px ${this.font}`;
      if (r > 8) ink.fillText(tokens, p.x, p.y + 0.5);
      const down = t < 0.8 && b ? b[2] : (n ? n[2] : 0);
      if (down) { ink.fillStyle = c.token; ink.font = `600 11px ${this.font}`; ink.fillText(`${down} on the ground`, p.x, p.y + r + 10); }
      if (kind.signals && now.part === 'look' && n) {
        // The bubble goes to the corner that is farthest from the links.
        const ways = now.links.filter(l => l[0] === a || l[1] === a).map(l => { const q = place(l[0] === a ? l[1] : l[0]); return Math.atan2(q.y - p.y, q.x - p.x); });
        const free = w => Math.min(4, ...ways.map(v => Math.abs(Math.atan2(Math.sin(w - v), Math.cos(w - v)))));
        const w = [-0.9, -2.2, -1.57, 0.9, 2.2, 1.57, 0, 3.14].reduce((x, y) => free(y) > free(x) + 0.05 ? y : x);
        const k = ease(part(t, 0, 0.3)), x = p.x + (r + 12) * Math.cos(w), y = p.y + (r + 12) * Math.sin(w);
        ink.globalAlpha = k; ink.fillStyle = c.text; ink.beginPath(); ink.roundRect(x - 9, y - 8, 18, 15, 5); ink.fill();
        ink.beginPath(); ink.moveTo(p.x + (r + 1) * Math.cos(w), p.y + (r + 1) * Math.sin(w)); ink.lineTo(x + 5 * Math.sin(w), y - 5 * Math.cos(w)); ink.lineTo(x - 5 * Math.sin(w), y + 5 * Math.cos(w)); ink.fill();
        ink.fillStyle = c.stage; ink.font = `600 10px ${this.font}`; ink.fillText(n[3], x, y);
      }
      ink.globalAlpha = 1;
    }

    // Tokens on their way.
    const dot = (x, y, n, colour = c.token, alpha = 1) => {
      if (!n) return;
      const r = 5.5 + 1.3 * Math.sqrt(n);
      ink.globalAlpha = alpha; ink.fillStyle = colour; ink.strokeStyle = c.stage; ink.lineWidth = 1.5;
      ink.beginPath(); ink.arc(x, y, r, 0, 7); ink.fill(); ink.stroke();
      ink.fillStyle = c.eye; ink.font = `700 9.5px ${this.font}`; ink.fillText(n, x, y + 0.5);
      ink.globalAlpha = 1;
    };
    // Where a stake lies: beside the place it is on, or on its side of the link.
    const lies = m => {
      const p = place(m[0]), q = place(m[1]);
      if (m[0] === m[1]) return { x: p.x, y: p.y + radius.get(m[0]) + 9 };
      const d = Math.hypot(q.x - p.x, q.y - p.y) || 1, k = kind.contest === 2 ? 0.4 : Math.max(0.5, 1 - (radius.get(m[1]) + 11) / d);
      return { x: p.x + (q.x - p.x) * k, y: p.y + (q.y - p.y) * k };
    };
    if (now.part === 'stake') for (const m of now.moves) if (m[3] === STAKED) { const p = place(m[0]), q = lies(m); dot(p.x + (q.x - p.x) * e, p.y + (q.y - p.y) * e, m[2]); }
    const stakes = now.part === 'settle' ? was.moves.filter(m => m[3] === STAKED) : [], late = stakes.length ? 0.42 : 0.1;
    for (const m of stakes) { const p = lies(m), q = place(kind.contest === 2 ? m[0] : m[1]), k = ease(part(t, 0.12, 0.42)); if (k < 1) dot(p.x + (q.x - p.x) * k, p.y + (q.y - p.y) * k, m[2]); }
    if (now.part !== 'stake') for (const [k, m] of now.moves.entries()) {
      const to = this.spots.has(m[1]) && place(m[1]), from = this.spots.has(m[0]) ? place(m[0]) : null;
      if (!to) continue;
      if (m[3] === RAIN) { const s = ease(part(t, 0.35 + 0.3 * (k * 0.618 % 1), 0.68 + 0.3 * (k * 0.618 % 1))); if (s > 0 && s < 1) dot(to.x, to.y - 170 * (1 - s), 1, c.token, Math.min(1, 3 * s)); continue; }
      if (!from) continue;
      const s = ease(part(t, late, 0.88));
      if (s <= 0 || s >= 1) continue;
      if (m[3] === TO_GROUND) dot(from.x, from.y + (radius.get(m[0]) + 10) * s, m[2]);
      else if (m[3] === MIND) {
        const hue = before.get(m[0]) || after.get(m[0]);
        ink.strokeStyle = `hsl(${hue[5] % 360} 62% 66%)`; ink.lineWidth = 4;
        ink.beginPath(); ink.arc(from.x + (to.x - from.x) * s, from.y + (to.y - from.y) * s, 8, 0, 7); ink.stroke();
      } else if ([PAID, BIRTH, TAKEN_IN, FOOD].includes(m[3])) { const u = m[3] === TAKEN_IN ? spot(m[0]) : from; dot(u.x + (to.x - u.x) * s, u.y + (to.y - u.y) * s, m[2]); }
    }
  }
}

/** What happened in this part, counted. */
export function happened(was, now, r) {
  const many = (n, one, more = `${one}s`) => `${n} ${n === 1 ? one : more}`;
  const sum = kind => now.moves.filter(m => m[3] === kind).reduce((s, m) => s + m[2], 0), count = kind => now.moves.filter(m => m[3] === kind).length;
  const keys = p => new Set(p.links.map(l => pair(l[0], l[1]))), a = keys(was), b = keys(now);
  const cut = [...a].filter(k => !b.has(k)).length, made = [...b].filter(k => !a.has(k)).length;
  const here = new Set(now.agents.map(x => x[0])), gone = was.agents.filter(x => !here.has(x[0])).length;
  switch (now.part) {
    case 'look': return r.fights ? `${many(now.links.length * 2, 'choice')} made by ${many(now.agents.length, 'agent')}.` : null;
    case 'stake': return `${many(sum(STAKED), 'token')} put down, ${now.moves.filter(m => m[0] === m[1]).reduce((s, m) => s + m[2], 0)} of them at home.`;
    case 'settle': {
      const paid = sum(PAID), ground = sum(TO_GROUND), taken = count(MIND);
      return [r.contest === 3 && (taken ? `${many(taken, 'place')} taken over.` : 'Everybody kept its place.'), paid ? `${many(paid, 'token')} went to somebody else.` : null, ground ? `${many(ground, 'token')} fell to the ground.` : null].filter(Boolean).join(' ') || null;
    }
    case 'gather': { const n = was.agents.reduce((s, x) => s + x[2], 0) - now.agents.reduce((s, x) => s + x[2], 0); const dams = r.flows ? was.agents.filter(x => x[4] === 2).length : 0;
      return [n ? `${many(n, 'token')} ${r.flows ? 'eaten' : 'picked up'}.` : null, dams ? `${many(dams, 'agent')} dammed ${dams === 1 ? 'its' : 'their'} place.` : null].filter(Boolean).join(' ') || null;
    }
    case 'flow': return sum(FOOD) ? `${many(sum(FOOD), 'token')} of food ran downhill.` : null;
    case 'wear': { const n = sum(FOOD) + sum(TO_GROUND); return n ? `${many(n, 'token')} wore off.` : null; }
    case 'catch': return count(MIND) ? `${many(count(MIND), 'mind')} taken over.` : null;
    case 'age': return sum(PAID) ? `${many(sum(PAID), 'token')} inherited.` : null;
    case 'pass': return count(PAID) ? `${many(count(PAID), 'token')} passed on.` : null;
    case 'breed': return count(BIRTH) ? `${many(count(BIRTH), 'child', 'children')} born, ${many(made, 'new link')}.` : null;
    case 'step': return made ? `${many(made, 'link')} moved.` : null;
    case 'buy': return made ? `${many(made, 'link')} bought.` : null;
    case 'cut': return cut ? `${many(cut, 'link')} cut.` : null;
    case 'room': return cut || made ? [cut && `${many(cut, 'link')} let go`, made && `${made} handed on`].filter(Boolean).join(', ') + '.' : null;
    default: return gone ? `${many(gone, 'agent')} gone, ${many(cut, 'link')} with ${gone === 1 ? 'it' : 'them'}${made ? `, ${many(made, 'new link')}` : ''}.` : null;
  }
}
