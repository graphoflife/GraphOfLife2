// Zoom out: merge neighbours again and again, beside the random twin.
import { Graph } from './graph.js';
import { look } from './looks.js';
import { isOld } from './page-life.js';
import { el, number } from './dom.js';

export function show(page, [given]) {
  const address = given || 'grown', old = isOld(address);
  let level = 0, frame = 0, wanted = '';
  const sides = ['The world', 'Its random twin'].map(name => {
    const canvas = el('canvas', { 'aria-label': name }), count = el('div', { class: 'count' });
    const graph = new Graph(canvas);
    graph.turn = [0, 0]; graph.flat = true; graph.steer();
    return { graph, count, box: el('div', {}, el('h2', {}, name), el('div', { class: 'stage' }, canvas, count)) };
  });
  const status = el('p', { class: 'note', role: 'status' }, 'Playing the world to step 512 …');
  const levels = el('div', { class: 'seg', role: 'group' }), charts = el('div'), table = el('div', { class: 'scroll' });
  const field = el('input', { value: address, spellcheck: 'false', 'aria-label': 'The number of a world' });
  page.append(el('h1', {}, 'Structure'),
    el('p', { class: 'lead' }, 'Neighbours are merged into one agent, again and again, so that only the large shape is left. The random twin has as many links for every agent and is otherwise chance. What the two do not share is structure. A world in pieces is read by its largest piece.'),
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); location.hash = `#/structure/${field.value.trim()}`; } }, field, el('button', { class: 'main' }, 'Read'), el('a', { href: `#/${old ? 'old-world' : 'world'}/${address}` }, 'Watch it live')),
    status, levels, el('div', { class: 'pair' }, sides.map(s => s.box)), charts, table);

  const worker = new Worker(new URL(old ? './engine-worker.js' : './life-worker.js', import.meta.url), { type: 'module' });
  const ask = k => { level = k; for (const b of levels.children) b.setAttribute('aria-pressed', String(+b.dataset.k === k)); worker.postMessage({ level: k }); worker.postMessage({ level: k, twin: true }); };
  worker.onerror = e => { status.textContent = e.message; };
  worker.onmessage = ({ data }) => {
    if (data.wrong) { status.textContent = data.wrong; status.className = 'wrong'; }
    if (typeof data.opened === 'string') field.value = data.opened;
    if (data.jumped) worker.postMessage({ read: true });
    if (data.readings) {
      const r = data.readings;
      wanted = r;
      status.textContent = `Step ${data.step}: ${number(r.agents)} agents${r.pieces > 1 ? ' in the largest piece' : ''}, ${number(r.links)} links.`;
      if (r.agents < 8) { status.textContent += ' Too few are left to speak of structure.'; return; }
      for (let k = 0; `level_${k}_agents` in r; k++) levels.append(el('button', { 'data-k': String(k), onclick: () => ask(k) }, k ? `Merged ${k}×` : 'As it is'));
      if (!levels.children.length) levels.append(el('button', { 'data-k': '0' }, 'As it is'));
      chart(r); readings(r);
      ask(0);
    }
    if ('level' in data && data.level === level) paint(sides[+data.twin], data);
  };
  worker.postMessage({ open: address, settle: 0 });
  worker.postMessage({ jump: 512 });

  function paint(side, { n, links, spots }) {
    side.count.replaceChildren(el('b', {}, number(n)), ' agents   ', el('b', {}, number(links.length / 2)), ' links');
    const degree = new Float32Array(n);
    for (const a of links) degree[a]++;
    const top = degree.reduce((a, b) => Math.max(a, b), 1), l = look('page'), at = new Float32Array(n * 4), inks = new Uint8Array(n * 4).fill(255);
    for (let i = 0; i < n; i++) {
      at.set(spots.subarray(i * 3, i * 3 + 3), i * 4);
      at[i * 4 + 3] = 1.6 + 0.9 * Math.sqrt(degree[i]);
      const c = 3 * Math.round(Math.log1p(degree[i]) / Math.log1p(top) * 255);
      inks.set(l.ramp.subarray(c, c + 3), i * 4);
    }
    side.graph.dress(l);
    side.graph.fitted = false;
    side.graph.set({ spots: at, inks, links });
  }

  function chart(r) {
    const lines = [['', 'The world', '--accent'], ['twin.', 'Random twin', '--muted']].map(([p, name, ink]) => {
      const points = [];
      for (let s = 1; s <= 512; s *= 2) if (r[`${p}around_${s}`]) points.push([r[`${p}around_${s}`], Math.max(0.02, r[`${p}clump_links_${s}`])]);
      return { name, ink, points };
    });
    const all = lines.flatMap(l => l.points);
    if (all.length < 3) return;
    const lx = all.map(p => Math.log10(p[0])), ly = all.map(p => Math.log10(p[1]));
    const x0 = Math.min(...lx), x1 = Math.max(...lx) + 0.05, y0 = Math.min(-0.3, ...ly), y1 = Math.max(1, ...ly) + 0.1;
    const X = v => 60 + (Math.log10(v) - x0) / (x1 - x0) * 560, Y = v => 250 - (Math.log10(v) - y0) / (y1 - y0) * 220;
    const ticks = (a, b) => [0.03, 0.1, 0.3, 1, 3, 10, 30, 100, 300, 1000].filter(t => Math.log10(t) >= a && Math.log10(t) <= b);
    const box = el('div', { class: 'panel', style: 'max-width:760px' }, el('h2', {}, 'Clumping'),
      el('p', { class: 'note' }, 'How far beyond chance agents alike in links stand together, as one looks at larger surroundings. A flat line: likeness ends somewhere. A line that goes on rising or falling: order at every scale.'));
    box.insertAdjacentHTML('beforeend', `<svg class="chart" viewBox="0 0 640 290" role="img" aria-label="Clumping against the size of the surroundings">
      ${ticks(y0, y1).map(t => `<line class="grid" x1="60" x2="620" y1="${Y(t)}" y2="${Y(t)}"/><text x="52" y="${Y(t) + 4}" text-anchor="end">${t}</text>`).join('')}
      ${ticks(x0, x1).map(t => `<text x="${X(t)}" y="268" text-anchor="middle">${t}</text>`).join('')}
      <line class="axis" x1="60" x2="620" y1="${Y(1)}" y2="${Y(1)}"/><text x="340" y="286" text-anchor="middle">agents in the surroundings</text>
      ${lines.map(l => l.points.length ? `<path fill="none" stroke="var(${l.ink})" stroke-width="2" d="M${l.points.map(p => `${X(p[0]).toFixed(1)} ${Y(p[1]).toFixed(1)}`).join('L')}"/><text style="fill:var(${l.ink})" x="${X(l.points.at(-1)[0]) - 4}" y="${Y(l.points.at(-1)[1]) - 8}" text-anchor="end">${l.name}</text>` : '').join('')}</svg>`);
    charts.append(box);
  }
  function readings(r) {
    const rows = [['Links per agent', 'links_per_agent'], ['Clumping of links', 'clump_links'], ['Power of its growth', 'order'], ['Clustering (closed corners)', 'clustering'], ['Dimension', 'dimension'], ['Typical distance', 'distance'], ['Largest hub, share of all agents', 'top_hub'], ['Kinds of neighbourhood within 2 steps', 'kinds_2'], ['Agents in loops or between them', 'in_core']];
    table.replaceChildren(el('table', { style: 'margin-top:16px' }, el('thead', {}, el('tr', {}, ['Reading', 'World', 'Random twin'].map(t => el('th', {}, t)))),
      el('tbody', {}, rows.map(([name, key]) => el('tr', {}, el('td', {}, name), el('td', {}, number(r[key], 3)), el('td', {}, number(r['twin.' + key], 3)))))));
  }
  const draw = () => { for (const s of sides) s.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  const theme = () => wanted && ask(level);
  addEventListener('themechange', theme);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', theme); worker.terminate(); };
}
