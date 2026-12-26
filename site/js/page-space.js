// A living space with matter in it (tree T): grow it, cool it, and watch packets and lumps form.
import { Graph } from './graph.js';
import { look, hues } from './looks.js';
import { views, seg } from './views.js';
import { el, number } from './dom.js';

const SPEEDS = [1, 2, 4, 8, 16, 32], HEAT = [0.1, 1];
const COLOURS = { lumps: 'Lumps', tokens: 'Tokens', age: 'Age', links: 'Links' };
const ENDS = { age: ['just born', 'the oldest'], links: ['fewest links', 'the most'], tokens: ['three colours of tokens', 'a packet'] };
const MEANS = {
  lumps: 'Large balls are packets. Packets that touch have the same colour: they are one lump. Small balls are agents with a single token, and dots are agents with none.',
  tokens: 'There are tokens of three colours. An agent with one of each holds a packet.',
  age: 'Counted in births since an agent was born. The agents change all the time, and the space stays.',
  links: 'How many neighbours an agent has.',
};
/** Where on the wheel of colours the three tokens stand. */
const TOKENS = [12, 95, 180];
/** What the worker tells about each agent. */
const ID = 0, HAS = 1, LUMP = 2, SIZE = 3, AGE = 4, LINKS = 5, EACH = 6;
/** How far from the middle of the map everything lies that is shown: one half ends at a quarter of the way around. The last bit opposite is left out, as it would be torn to all sides. */
const EDGE = { half: Math.PI / 2, all: Math.PI * 0.86 };
const mix = (a, b, t) => a.map((x, k) => x + (b[k] - x) * t);

class MatterWorld {
  constructor(canvas) { this.graph = new Graph(canvas); this.colour = 'lumps'; this.half = false; this.focus = null; this.wearing = 'page'; this.retheme(); }
  retheme(key = this.wearing) { this.wearing = key; this.look = look(key); this.hues = hues(this.look.light); this.graph.dress(this.look); if (this.last) this.paint(); }

  paint() {
    const { n: all, at, about, links: pairs } = this.last, { ramp, stops, inner, link, light } = this.look;
    const shown = [], place = new Int32Array(all).fill(-1), map = new Float32Array(all * 3), edge = this.half ? EDGE.half : EDGE.all;
    let wide = 0;
    for (let i = 0; i < all * 4; i++) wide += at[i] ** 2;
    wide = Math.sqrt(wide / all);
    // As on a map of the globe around one pole: the direction stays, and the distance is the way along the space.
    for (let i = 0; i < all; i++) {
      const [x, y, z, w] = at.subarray(i * 4, i * 4 + 4), flat = Math.hypot(x, y, z), way = Math.atan2(flat, w), far = wide * way / Math.max(flat, 1e-6);
      map[i * 3] = x * far; map[i * 3 + 1] = y * far; map[i * 3 + 2] = z * far;
      if (way <= edge) { place[i] = shown.length; shown.push(i); }
    }
    this.shown = shown;
    const n = shown.length, spots = new Float32Array(n * 4), inks = new Uint8Array(n * 4), ids = new Uint32Array(n), links = [];
    for (let k = 0; k < pairs.length; k += 2) if (place[pairs[k]] >= 0 && place[pairs[k + 1]] >= 0) links.push(place[pairs[k]], place[pairs[k + 1]]);
    const tone = k => [...this.hues.subarray(k * 3, k * 3 + 3)], strong = stops.at(-1), pale = mix(inner, link, light ? 0.55 : 0.6), by = { age: AGE, links: LINKS }[this.colour];
    let low = Infinity, high = 0;
    if (by) for (const i of shown) { const v = Math.log1p(about[i * EACH + by]); if (v < low) low = v; if (v > high) high = v; }
    // Around the agent that was clicked: itself with its lump, and who is one link away, or up to two where there is no lump.
    let near = null;
    if (this.focus !== null) {
      const who = shown.findIndex(i => about[i * EACH + ID] === this.focus);
      if (who < 0) this.focus = null; else {
        near = new Uint8Array(n); near[who] = 3;
        const lump = about[shown[who] * EACH + LUMP];
        if (lump >= 0) for (let k = 0; k < n; k++) if (about[shown[k] * EACH + LUMP] === lump) near[k] = 3;
        for (const v of lump >= 0 ? [2] : [2, 1]) { const add = []; for (let k = 0; k < links.length; k += 2) { const [a, b] = [links[k], links[k + 1]]; if (near[a] > v && !near[b]) add.push(b); if (near[b] > v && !near[a]) add.push(a); } for (const k of add) near[k] = v; }
      }
    }
    for (let k = 0; k < n; k++) {
      const i = shown[k], o = i * EACH, has = about[o + HAS], many = (has & 1) + (has >> 1 & 1) + (has >> 2);
      spots.set(map.subarray(i * 3, i * 3 + 3), k * 4);
      spots[k * 4 + 3] = [by ? 0.6 : 0.22, 0.5, 0.7, 1.35][many];
      let c = pale;
      if (by) c = [...ramp.subarray(3 * Math.round((Math.log1p(about[o + by]) - low) / Math.max(0.01, high - low) * 255)).subarray(0, 3)];
      else if (many === 3) c = this.colour === 'tokens' ? strong : tone(Math.floor(about[o + LUMP] * 0.61803398875 % 1 * 256));
      else if (many) c = this.colour === 'tokens' ? mix(tone(TOKENS[has & 1 ? 0 : has & 2 ? 1 : 2]), tone(TOKENS[has & 4 ? 2 : has & 2 ? 1 : 0]), 0.5) : mix(pale, strong, 0.45);
      if (near && !near[k]) c = mix(c, inner, 0.82);
      inks.set([...c.map(Math.round), 255], k * 4);
      ids[k] = about[o + ID];
    }
    const m = links.length / 2, tints = new Uint8Array(m * 4), thick = new Float32Array(m), faint = Math.min(90, 2600 / Math.sqrt(m + 1)) * (light ? 1.7 : 1) * (by ? 1.6 : 1);
    for (let k = 0; k < m; k++) {
      const a = links[2 * k], b = links[2 * k + 1], one = about[shown[a] * EACH + LUMP], bond = one >= 0 && one === about[shown[b] * EACH + LUMP], lit = !near || near[a] && near[b];
      const c = bond || by ? [0, 1, 2].map(c => inks[a * 4 + c] + inks[b * 4 + c] >> 1) : link;
      tints.set([...c.map(Math.round), !lit ? 9 : bond ? 235 : near ? 90 : faint], k * 4);
      thick[k] = bond ? 1.7 : lit && near ? 0.35 : 0.2;
    }
    const fresh = new Uint8Array(n);
    this.graph.set({ spots, inks, links: Uint32Array.from(links), linkInks: tints, thick, ids, fresh });
  }

  /** What stands at a place of the picture. */
  pickAt(k) {
    if (k < 0) { this.focus = null; this.paint(); return ''; }
    const o = this.shown[k] * EACH, a = this.last.about, many = [0, 1, 1, 2, 1, 2, 2, 3][a[o + HAS]];
    this.focus = a[o + ID];
    this.paint();
    return `${many === 3 ? a[o + SIZE] > 1 ? `A packet in a lump of ${a[o + SIZE]}` : 'A packet on its own' : many ? `${many} token${many > 1 ? 's' : ''}` : 'No token'}, ${a[o + LINKS]} links, born ${number(a[o + AGE])} births ago`;
  }
}

const RULE = [
  ['The space', 'It grows from eight agents that divide like cells. A mother and her child share the neighbours, and both keep those on the border between them. The smallest closed 3D network is at the start, and dividing hands the three dimensions down.'],
  ['Life and death', 'Agents die and divide all the time, but only with care: where it neither tears nor pinches the space. A lost link leaves something to pay with, and every new link must be paid for. So the space stays, though nobody in it does.'],
  ['Packets', 'Tokens of three colours wander from agent to agent. None is ever made or lost. Different colours hold together, two of the same colour never share an agent. When it is cold, one of each stay together: a packet.'],
  ['Lumps', 'Packets on linked agents pull each other. Packets two steps apart push each other away. So lumps grow, but only up to a size. Nobody wrote that size down. Without the push there are a few large heaps.'],
];

export function show(page) {
  let playing = true, frame = 0, seed = 1 + Math.floor(Math.random() * 999), agents = 1500, push = true, living = true, cooling = true, history = [], busy = false;
  const canvas = el('canvas', { 'aria-label': 'A living network of three dimensions, with packets of tokens in it' });
  const count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' }), stage = el('div', { class: 'stage' }, canvas, count, told);
  const world = new MatterWorld(canvas), worker = new Worker(new URL('./matter-worker.js', import.meta.url), { type: 'module' });
  const tell = m => worker.postMessage(m);
  world.graph.turn = [0.5, 0.35];

  const play = el('button', { class: 'main', onclick: () => run(!playing) }, 'Pause');
  const run = on => { playing = on; play.textContent = on ? 'Pause' : 'Play'; tell({ playing: on }); };
  const speedText = el('span', { class: 'note' }), speed = el('input', { type: 'range', min: '0', max: String(SPEEDS.length - 1), value: '3', 'aria-label': 'Rounds a second' });
  const pace = () => { const s = SPEEDS[speed.value]; speedText.textContent = `up to ${s} round${s > 1 ? 's' : ''} a second`; tell({ speed: s }); };
  speed.addEventListener('input', pace);
  const skip = el('button', { onclick: () => { if (!busy) { busy = true; skip.disabled = true; tell({ skip: 1000 }); } } }, 'Skip 1,000 rounds');
  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns the network slowly', onclick: () => { const on = world.graph.spin = !world.graph.spin; turn.setAttribute('aria-pressed', String(on)); } }, 'Turn');

  // The slider goes by doublings, so that the cold end has room.
  const toHeat = v => HEAT[0] * (HEAT[1] / HEAT[0]) ** (v / 100), fromHeat = h => 100 * Math.log(h / HEAT[0]) / Math.log(HEAT[1] / HEAT[0]);
  const heatText = el('b'), heat = el('input', { type: 'range', min: '0', max: '100', step: '1', id: 'heat', oninput: () => { cools(false); heatText.textContent = toHeat(+heat.value).toFixed(2); tell({ heat: toHeat(+heat.value) }); } });
  const cool = el('button', { onclick: () => cools(!cooling) }, 'Cools down slowly');
  const cools = on => { cooling = on; cool.setAttribute('aria-pressed', String(on)); tell({ cooling: on }); };

  const facts = Object.fromEntries([['packets', 'Packets'], ['lumps', 'Lumps of 4 or more'], ['usual', 'Usual lump'], ['ages', 'Everybody replaced'], ['old', 'First agents left'], ['clean', 'In a clean space']].map(([k, name]) => [k, { name, dd: el('dd', {}, '–') }]));
  const bars = el('div', { class: 'lump-bars' });
  worker.onerror = e => { told.textContent = e.message || 'The space could not start.'; };
  worker.onmessage = ({ data }) => {
    if ('left' in data) { busy = data.left > 0; skip.disabled = busy; told.textContent = busy ? `Still ${number(data.left)} rounds to skip …` : ''; return; }
    // While the space grows the camera goes along at once.
    if (data.growing) world.graph.fitted = false;
    world.last = data;
    world.paint();
    count.replaceChildren(...(data.growing ? ['The space grows: ', el('b', {}, number(data.n)), ' agents'] : ['round ', el('b', {}, number(data.round)), '   agents ', el('b', {}, number(data.n)), '   links ', el('b', {}, number(data.links.length / 2)), '   heat ', el('b', {}, data.heat.toFixed(2))]));
    if (data.growing) return;
    if (cooling) { heat.value = fromHeat(data.heat); heatText.textContent = data.heat.toFixed(2); }
    const s = data.sizes, sum = s.reduce((a, b) => a + b, 0), usual = s.reduce((a, b) => a + b * b, 0) / Math.max(1, sum);
    facts.packets.dd.textContent = `${sum} of ${data.of}`;
    facts.lumps.dd.textContent = s.filter(v => v >= 4).length;
    facts.usual.dd.textContent = sum ? `${number(usual, 1)} packet${usual > 1 ? 's' : ''}` : '–';
    facts.ages.dd.textContent = `${number(data.ages, 1)} times`;
    if (data.state) { facts.old.dd.textContent = number(data.state.old); facts.clean.dd.textContent = `${number(data.state.clean * 100, 1)}%`; }
    const top = Math.max(15, s[0] || 0);
    bars.replaceChildren(...s.filter(v => v > 1).slice(0, 40).map(v => el('i', { style: `height:${v / top * 100}%`, title: `${v} packets` })));
  };

  const view = views([world], [stage], { COLOURS, ENDS, MEANS, bar: w => w.colour === 'tokens' ? `linear-gradient(90deg, ${TOKENS.map((t, k) => { const c = `rgb(${[...w.hues.subarray(t * 3, t * 3 + 3)].join(', ')})`; return `${c} ${k * 25}%, ${c} ${k * 25 + 25}%`; }).join(', ')}, rgb(${w.look.stops.at(-1).map(Math.round).join(', ')}) 75%)` : null });
  const start = () => { world.focus = null; world.last = null; world.graph.fitted = false; told.textContent = ''; bars.replaceChildren(); for (const f of Object.values(facts)) f.dd.textContent = '–'; busy = false; skip.disabled = false; tell({ open: { agents, push, seed } }); tell({ playing, living }); cools(true); pace(); };
  const choice = (name, box, say) => el('div', { class: 'choice' }, el('h3', {}, name), box, el('p', { class: 'note' }, say));

  page.append(
    el('div', { class: 'head' }, el('h1', {}, 'Space')),
    el('p', { class: 'lead' }, 'A network that grows into a space of three dimensions, and keeps its shape while everybody in it dies and is replaced. Tokens wander on it. When it cools, they form packets, and the packets form lumps.'),
    el('div', { class: 'desk' },
      el('div', {}, stage,
        el('div', { class: 'row controls' },
          el('div', { class: 'row' }, play, skip, speed, speedText),
          el('div', { class: 'row' }, seg([[false, 'Nearly all'], [true, 'One half']], false, h => { world.half = h; world.graph.fitted = false; if (world.last) world.paint(); }, 'How much of the space is shown'), turn, el('button', { onclick: () => world.graph.home() }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'))),
        el('div', { class: 'row controls' }, view.colours, view.styles),
        el('div', { class: 'row controls' }, view.looks, view.legend),
        view.means,
        el('p', { class: 'note' }, 'This space has no edge. It closes on itself, as the surface of the earth does, but with one dimension more. A map cannot show all of the earth without a cut either. So the middle of the picture is true, and the outer part is stretched, as the south is on a map around the north pole. "One half" shows only the part that is hardly stretched. Click on an agent to see what is around it.')),
      el('div', { class: 'side' },
        el('div', { class: 'panel' }, el('h2', {}, 'Try it'),
          choice('Heat', el('div', { class: 'heat' }, heat, heatText, cool), 'Warm it up, and the lumps and packets fall apart again.'),
          choice('Packets two steps apart', seg([[true, 'Push each other'], [false, 'Do not']], true, p => { push = p; tell({ push: p }); }, 'Packets two steps apart'), 'Without the push, lumps run together to a few heaps.'),
          choice('Agents', seg([[true, 'Die and divide'], [false, 'Stay']], true, l => { living = l; tell({ living: l }); }, 'Agents'), 'In each round one agent of 100 is replaced.'),
          choice('Size of the space', el('div', { class: 'row' }, seg([[1500, '1,500'], [3000, '3,000'], [6000, '6,000']], 1500, n => { agents = n; start(); }, 'Number of agents'), el('button', { onclick: () => { seed++; start(); } }, 'New space')), 'A larger space has more lumps, not larger ones. It also plays more slowly.')),
        el('div', { class: 'panel' }, el('h2', {}, 'What is there now'), el('dl', { class: 'facts' }, Object.values(facts).map(f => el('div', {}, el('dt', {}, f.name), f.dd))),
          el('h3', {}, 'All lumps, the largest first'), bars))),
    el('h2', {}, 'How it works'),
    el('div', { class: 'cards' }, RULE.map(([name, say]) => el('div', { class: 'panel' }, el('h3', {}, name), el('p', {}, say)))),
    el('p', { class: 'note' }, 'What is not explained yet: the greatest number of agents is set from outside, and so are the pull and the push. This is a rule of its own, not one of our laws, so it has no number for the page World. How it was found and tested is written in ', el('a', { href: '#/tree/T' }, 'branch T of the tree'), '.'));

  world.graph.steer(k => { told.textContent = world.last && world.shown ? world.pickAt(k) : ''; });
  view.wear();
  addEventListener('themechange', view.wear);
  start();
  const draw = () => { world.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', view.wear); worker.terminate(); };
}
