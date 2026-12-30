// Two small pictures of the page 3DWorldGen: a flat cut through the box in true scale, and how the chance of a link falls with distance.
import { tip, meaning } from './rules.js';
import { el, number } from './dom.js';

const css = name => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
const NEAR = 260; // about so many points are shown beside the cut

/** `turn(z)` asks for the densities at a depth from 0 to 1, `pick(i)` is told which point was tapped. */
export function slice(pick, turn) {
  const canvas = el('canvas', { role: 'img', 'aria-label': 'A flat cut through the box, with one point, its links and its reach', onclick: e => tap(e) });
  const says = el('p', { class: 'note' }), box = el('div', { class: 'cut' }, canvas);
  const shade = document.createElement('canvas');
  let g = null, who = 0, density = null, near = [], thick = 0;

  /** From one place to another the short way around. The box is 1 wide. */
  const way = (a, b) => { const d = a - b; return d - Math.round(d); };
  const at = i => [g.spots[i * 5], g.spots[i * 5 + 1], g.spots[i * 5 + 2]];
  /** The point that stands in the middle of attention: one near the middle of the box with about as many links as usual. */
  function choose() {
    let best = 0, least = Infinity;
    const usual = g.facts.links_per_node;
    for (let i = 0; i < g.n; i += Math.ceil(g.n / 20000)) {
      const [x, y] = at(i), off = Math.hypot(x - 0.5, y - 0.5) + 0.15 * Math.abs(Math.log((g.spots[i * 5 + 3] + 0.5) / (usual + 0.5)));
      if (off < least) { least = off; best = i; }
    }
    return best;
  }
  function look(i) {
    who = i;
    if (!g.n) { density = null; draw(); return; }
    const z = at(i)[2], depth = g.facts.depth;
    thick = Math.min(depth / 2, Math.max(0.004, depth * NEAR / g.n / 2));
    near = [];
    for (let k = 0; k < g.n; k++) if (Math.abs(way(g.spots[k * 5 + 2] / depth, z / depth)) * depth <= thick && near.length < 4 * NEAR) near.push(k);
    turn(z / depth);
    draw();
  }
  function tap(e) {
    if (!g?.n) return;
    const b = canvas.getBoundingClientRect(), x = (e.clientX - b.left) / b.width, y = 1 - (e.clientY - b.top) / b.height;
    let best = -1, least = Infinity;
    for (const k of [...near, ...linked()]) { const [a, c] = at(k), d = Math.hypot(way(a, x), way(c, y)); if (d < least) { least = d; best = k; } }
    if (best >= 0) { look(best); pick(best); }
  }
  const linked = () => { const out = []; for (let k = 0; k < g.links.length; k += 2) { if (g.links[k] === who) out.push(g.links[k + 1]); else if (g.links[k + 1] === who) out.push(g.links[k]); } return out; };

  function draw() {
    const wide = Math.round(canvas.clientWidth * Math.min(2, devicePixelRatio || 1)), c = canvas.getContext('2d');
    if (!wide) return;
    if (canvas.width !== wide) canvas.width = canvas.height = wide;
    const [stage, ink, accent, gold] = ['--stage', '--text', '--accent', '--gold'].map(css), dot = wide / 300;
    c.globalAlpha = 1; c.fillStyle = stage; c.fillRect(0, 0, wide, wide);
    if (!g?.n) { says.textContent = 'No point is left.'; return; }
    if (density) {
      const { side } = density, p = shade.getContext('2d');
      shade.width = shade.height = side;
      p.fillStyle = accent; p.fillRect(0, 0, side, side);
      const picture = p.getImageData(0, 0, side, side);
      // By doublings: from a sixteenth of the mean, which is dark, to 16 times the mean.
      for (let y = 0; y < side; y++) for (let x = 0; x < side; x++) picture.data[((side - 1 - y) * side + x) * 4 + 3] = 150 * Math.min(1, Math.max(0, (Math.log2(density.at[y * side + x] + 1e-9) + 4) / 8));
      p.putImageData(picture, 0, 0);
      c.imageSmoothingEnabled = true;
      c.drawImage(shade, 0, 0, wide, wide);
    }
    const [x0, y0, z0] = at(who), X = x => x * wide, Y = y => (1 - y) * wide;
    // What reaches over the edge comes in on the other side: so everything around the point is drawn once more beside each edge.
    const everywhere = paint => { for (const a of [-1, 0, 1]) for (const b of [-1, 0, 1]) paint(x0 + a, y0 + b); };
    const own = g.spots[who * 5 + 4] || g.facts.radius || 0, equal = g.facts.equal_radius;
    c.fillStyle = ink;
    for (const k of near) { const [x, y, z] = at(k); c.globalAlpha = 0.75; c.beginPath(); c.arc(X(x), Y(y), 1.5 * dot, 0, 7); c.fill(); }
    c.globalAlpha = 1; c.lineWidth = 1.3 * dot; c.strokeStyle = c.fillStyle = gold;
    const others = linked().map(k => { const [x, y] = at(k); return [way(x, x0), way(y, y0)]; });
    everywhere((x, y) => {
      for (const [dx, dy] of others) { c.beginPath(); c.moveTo(X(x), Y(y)); c.lineTo(X(x + dx), Y(y + dy)); c.stroke(); c.beginPath(); c.arc(X(x + dx), Y(y + dy), 2.2 * dot, 0, 7); c.fill(); }
      if (own > 0) { c.beginPath(); c.arc(X(x), Y(y), own * wide, 0, 7); c.stroke(); }
      c.setLineDash([4 * dot, 4 * dot]);
      if (equal > 0 && Math.abs(own - equal) > 0.02 * equal) { c.beginPath(); c.arc(X(x), Y(y), equal * wide, 0, 7); c.stroke(); }
      c.setLineDash([]);
      c.beginPath(); c.arc(X(x), Y(y), 4 * dot, 0, 7); c.fill();
    });
    const same = own > 0 && Math.abs(own - equal) <= 0.02 * equal, rule = g.told.links[0];
    says.replaceChildren(...[tip('This picture', () => meaning('A cut through the box', 'The box is 1 wide and drawn in true scale. The cut goes flat through one point, which is chosen for you until you tap another one.', [
      ['', 'Dots', `Points at most ${number(thick, 3)} above or below the cut.`], density && ['', 'Bright places', 'Here points are more likely. From black to bright it is 256 times.'],
      ['', 'Yellow lines', 'The links of the point, as seen from above. Those over the edge come in on the other side.'],
      own > 0 && ['', 'Circle', { closest: 'Just far enough for the closest ones this point asks for.', between: 'Just far enough for the closest ones this point asks for.', radii: 'The radius that this point drew.' }[rule] || 'The radius, the same for all.'],
      ['', 'Dashed circle', 'A ball of this size would hold as many points as a point has links on average, if all stood evenly. It takes the place of a radius where the rule has none.']].filter(Boolean))),
    ` At ${number(z0 / g.facts.depth, 2)} of the depth. `, own > 0 && `Circle: reach ${number(own, 3)}${same ? ', the same as the equal radius' : ''}. `, !same && equal > 0 && `Dashed: equal radius ${number(equal, 3)}. `, 'Tap another point.'].filter(Boolean));
  }
  return { box, says, draw, look,
    show: (grown, same) => { g = grown; density = null; look(same && who < g.n ? who : g.n ? choose() : 0); },
    shade: s => { if (!g?.n || Math.abs(s.z - at(who)[2] / g.facts.depth) > 1e-6) return; density = s.density && { side: s.side, at: s.density }; draw(); } };
}

/** The chance of a link against the distance: bars as it came out, and a line by the rule, where the rule says one. */
export function curve(g) {
  const W = 300, H = 150, left = 34, low = 118, high = 12, top = Math.max(...g.rule, ...g.came, 1e-6), nice = [1, 0.5, 0.2, 0.1, 0.05, 0.02, 0.01].findLast(t => t >= top) || top;
  const X = d => left + d / g.far * (W - left - 8), Y = p => low - p / nice * (low - high), wide = (W - left - 8) / g.came.length;
  const ticks = [0.5, 0.2, 0.1, 0.05, 0.02, 0.01, 0.005, 0.002].find(t => g.far / t >= 2.5) || 0.001, marks = Array.from({ length: Math.floor(g.far / ticks) + 1 }, (_, k) => +(k * ticks).toFixed(4));
  const { equal_radius: equal } = g.facts;
  const box = el('div');
  box.innerHTML = `<svg class="chart" viewBox="0 0 ${W} ${H}" role="img" aria-label="The chance of a link against the distance">
    ${[0, nice / 2, nice].map(p => `<line class="grid" x1="${left}" x2="${W - 8}" y1="${Y(p)}" y2="${Y(p)}"/><text x="${left - 5}" y="${Y(p) + 4}" text-anchor="end">${number(p * 100, 1)}%</text>`).join('')}
    ${marks.map(d => `<text x="${X(d)}" y="${low + 14}" text-anchor="middle">${d}</text>`).join('')}
    <text x="${(left + W) / 2}" y="${H - 4}" text-anchor="middle">distance, the box is 1 wide</text>
    ${g.came.map((p, k) => p > 0 ? `<rect class="came" x="${(X(0) + k * wide + 0.5).toFixed(1)}" width="${(wide - 1).toFixed(1)}" y="${Y(p).toFixed(1)}" height="${(low - Y(p)).toFixed(1)}"/>` : '').join('')}
    ${equal > 0 && equal < g.far ? `<line class="equal" x1="${X(equal)}" x2="${X(equal)}" y1="${high}" y2="${low}"/>` : ''}
    ${g.rule.length ? `<path class="rule-line" d="M${g.rule.map((p, k) => `${X(g.far * k / (g.rule.length - 1)).toFixed(1)} ${Y(p).toFixed(1)}`).join('L')}"/>` : ''}</svg>`;
  return [box, el('p', { class: 'note' }, 'Of all pairs so far apart, how many are linked? ', g.rule.length ? 'The line is the rule, the bars are what came out' : 'The bars are what came out', g.told.moved[1] || g.told.cut[1] || g.told.leaves[1] || g.told.limit[1] || g.told.pieces[1] || g.told.lone[1] || g.told.small_pieces[1] ? ', after everything done afterwards. ' : '. ', 'The dashed line is the dashed circle.')];
}
