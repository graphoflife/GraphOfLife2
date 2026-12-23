// Type or build a number, and watch that world live.
import { LiveWorld, COLOURS, ENDS, MEANS, TRADE } from './world.js';
import { LOOKS, look, hues, gradient } from './looks.js';
import { DIGITS, BASELINE, parse, text } from './law.js';
import { menus } from './rules.js';
import { el, number } from './dom.js';

const SPEEDS = [1, 2, 4, 8, 16, 32, 64, 128, 256];
const CHARTS = [['agents', 'Agents'], ['links', 'Links'], ['births', 'Births per agent and step'], ['gini', 'Inequality (Gini)'], ['strategies', 'Kinds of mind'], ['median_age', 'Median age']];

// How the author or a visitor likes to see worlds is remembered on their own computer.
const KEY = 'gol.look';
const liked = () => { try { return { look: 'page', style: 'solid', ...JSON.parse(localStorage.getItem(KEY) || '{}') }; } catch { return { look: 'page', style: 'solid' }; } };
const like = l => { try { localStorage.setItem(KEY, JSON.stringify(l)); } catch { /* kept for the visit */ } };

export function show(page, [given]) {
  const taste = liked();
  if (!LOOKS[taste.look]) taste.look = 'page';
  let address = given || BASELINE, playing = true, flat = false, frame = 0, history = {};
  const wheel = l => { const h = hues(l.light); return `linear-gradient(90deg, ${Array.from({ length: 17 }, (_, i) => { const k = 3 * Math.min(255, i * 16); return `rgb(${h[k]}, ${h[k + 1]}, ${h[k + 2]})`; }).join(', ')})`; };
  const canvas = el('canvas', { 'aria-label': 'The network of the world' });
  const count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' });
  const stage = el('div', { class: 'stage' }, canvas, count, told);
  const field = el('input', { value: address, 'aria-label': 'The number of a world', spellcheck: 'false' });
  const wrong = el('p', { class: 'wrong', role: 'alert' });
  const play = el('button', { class: 'main', onclick: () => run(!playing) }, 'Pause');
  const speed = el('input', { type: 'range', min: '0', max: String(SPEEDS.length - 1), value: '3', 'aria-label': 'Steps a second' });
  const speedText = el('span', { class: 'note' }, '8 steps a second');
  speed.addEventListener('input', () => { const s = SPEEDS[speed.value]; speedText.textContent = `${s} step${s > 1 ? 's' : ''} a second`; world.tell({ speed: s }); });
  const means = el('p', { class: 'note' });
  const bar = el('span', { class: 'bar' }), low = el('span'), high = el('span'), legend = el('div', { class: 'legend' }, low, bar, high);
  const explain = () => {
    const ends = ENDS[world.colour];
    low.textContent = ends?.[0] || ''; high.textContent = ends?.[1] || '';
    const tone = k => `rgb(${world.look.ramp.slice(3 * TRADE[k], 3 * TRADE[k] + 3).join(', ')})`;
    bar.style.background = world.colour === 'trades' ? `linear-gradient(90deg, ${tone(0)} 50%, ${tone(1)} 50%)` : ends ? gradient(world.look) : wheel(world.look);
    means.textContent = MEANS[world.colour] + (world.rings ? ` Now ${Math.floor(world.rings.share * 100)}% of the links are in a loop. Half of these are in ${number(world.rings.half)} short ones or fewer. The most for one link is ${number(world.rings.top)}.` : '');
  };
  const run = on => { playing = on; play.textContent = on ? 'Pause' : 'Play'; world.tell({ playing: on }); };

  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns the network slowly', onclick: () => { const on = world.graph.spin = !world.graph.spin; turn.setAttribute('aria-pressed', String(on)); } }, 'Turn');
  const rules = menus(go);
  const sparks = CHARTS.map(([key, label]) => { const b = el('b', {}, '–'), box = el('div'); return { key, b, box, all: el('div', { class: 'spark' }, el('span', {}, label), b, box) }; });
  const seg = (options, now, pick) => { const box = el('div', { class: 'seg', role: 'group' }); for (const [k, v] of options) box.append(el('button', { 'aria-pressed': String(k === now), onclick: e => { for (const b of box.children) b.setAttribute('aria-pressed', String(b === e.currentTarget)); pick(k); } }, v)); return box; };

  const colours = seg(Object.entries(COLOURS), 'wealth', c => { world.colour = c; if (world.last) world.paint(); explain(); });
  const looks = el('div', { class: 'looks', role: 'group', 'aria-label': 'Colours' }, Object.entries(LOOKS).map(([key, l]) => {
    const dot = el('i');
    const b = el('button', { type: 'button', 'data-look': key, onclick: () => { taste.look = key; like(taste); wear(); } }, dot, l.name);
    return b;
  }));
  function wear() {
    for (const b of looks.children) {
      const l = look(b.dataset.look);
      b.setAttribute('aria-pressed', String(b.dataset.look === taste.look));
      b.firstChild.style.background = `${gradient(l)} content-box, rgb(${l.outer.map(Math.round)})`;
    }
    world.retheme(taste.look);
    const l = world.look, own = taste.look !== 'page', c = (k, v) => stage.style.setProperty(k, own ? v : ''), rgb = a => a.map(Math.round).join(', ');
    // Words on the picture take the colours of the look, so that they can be read on every stage.
    c('--stage', `rgb(${rgb(l.outer)})`); c('--halo-rgb', rgb(l.outer)); c('--muted', l.light ? '#5d5846' : '#b3bcc0'); c('--accent', `rgb(${rgb(l.stops.at(l.light ? -2 : -1))})`);
    c('--panel-rgb', rgb(l.outer)); stage.style.color = own ? (l.light ? '#2b2a24' : '#eef1f0') : '';
    explain();
  }
  page.append(
    el('div', { class: 'head' }, el('h1', {}, 'World')),
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); go(field.value.trim()); } }, field,
      el('button', { class: 'main' }, 'Open'),
      el('button', { type: 'button', title: 'A new seed for the same law', onclick: () => { const a = parse(address); a.s++; go(text(a)); } }, 'Next seed'),
      el('button', { type: 'button', title: 'Change one digit of the law by chance', onclick: oneDigit }, 'Change one digit')),
    wrong,
    el('div', { class: 'desk' },
      el('div', {}, stage,
        el('div', { class: 'row controls' },
          el('div', { class: 'row' }, play, el('button', { onclick: () => { run(false); world.tell({ step: 1 }); } }, 'One step'), el('button', { onclick: () => { told.textContent = 'Playing on to step ' + (now + 1000) + ' …'; world.tell({ jump: now + 1000 }); } }, 'On by 1,000'), speed, speedText),
          el('div', { class: 'row' }, seg([[false, '3D'], [true, '2D']], false, f => { flat = f; go(address, true); }),
            turn, el('button', { onclick: () => world.graph.home() }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'),
            el('a', { id: 'toLearn', href: '#' }, 'How it works'), el('a', { id: 'toStructure', href: '#' }, 'See its structure'))),
        el('div', { class: 'row controls' },
          colours,
          seg([['solid', 'Balls'], ['glow', 'Glow'], ['rings', 'Rings']], taste.style, s => { world.graph.style = taste.style = s; like(taste); })),
        el('div', { class: 'row controls' }, looks, legend),
        means),
      el('div', { class: 'side' },
        el('div', { class: 'panel sparks' }, sparks.map(s => s.all)),
        el('div', { class: 'panel' }, el('h2', {}, 'The law'), rules.digits),
        el('div', { class: 'panel' }, el('h2', {}, 'Mind, chance and size'), rules.others))));

  let now = 0;
  const world = new LiveWorld(canvas, { on: {
    opened: a => { address = a; field.value = a; wrong.textContent = ''; fill(); if (decodeURIComponent(location.hash) !== `#/world/${a}`) window.history.replaceState(null, '', `#/world/${a}`); },
    wrong: w => { wrong.textContent = w; },
    draw: d => {
      now = d.step;
      if (world.rings) explain();
      count.replaceChildren('step ', el('b', {}, d.step.toLocaleString('en-US')), '   agents ', el('b', {}, d.n.toLocaleString('en-US')), '   links ', el('b', {}, (d.links.length / 2).toLocaleString('en-US')));
      if (d.n < 2) told.textContent = 'The world died: one agent holds everything.';
      else if (d.still >= 64) told.textContent = 'The world stands still: nothing has happened for 64 steps.';
    },
    jumped: () => { told.textContent = ''; },
    lives: (r, step) => {
      for (const s of sparks) {
        const v = r[s.key];
        if (v === undefined) continue;
        const list = history[s.key] ||= [];
        list.push([step, v]);
        if (list.length > 400) list.splice(0, list.length, ...list.filter((_, i) => i % 2));
        s.b.textContent = number(v, 3);
        const top = Math.max(...list.map(p => p[1]), 1e-9), from = list[0][0], span = Math.max(1, step - from);
        s.box.innerHTML = `<svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true"><path d="M${list.map(p => `${((p[0] - from) / span * 100).toFixed(2)} ${(29 - p[1] / top * 27).toFixed(2)}`).join('L')}"/></svg>`;
      }
    },
  } });
  world.graph.steer(i => { const a = world.pickAt(i); told.textContent = a ? `${number(a.tokens)} tokens, ${a.links} links, born ${number(a.age)} steps ago, this mind for ${number(a.mindAge)}${parse(address).y ? `, ${ENDS.trades[a.trade]}` : ''}` : ''; });

  function fill() {
    rules.fill(address);
    // Trades are a colour only where there are two.
    const last = colours.lastChild, two = parse(address).y > 0;
    last.hidden = !two;
    if (!two && world.colour === 'trades') colours.firstChild.click();
    document.getElementById('toStructure').href = `#/structure/${address}`;
    document.getElementById('toLearn').href = `#/learn/${address}`;
  }
  function change(k, v) { const a = parse(address); a.law = a.law.slice(0, k) + v + a.law.slice(k + 1); go(text(a)); }
  function oneDigit() {
    const a = parse(address), k = Math.floor(Math.random() * 9), others = DIGITS[k][2].length;
    const v = (+a.law[k] + 1 + Math.floor(Math.random() * (others - 1))) % others;
    change(k, v);
  }
  function go(next) {
    history = {}; told.textContent = '';
    world.open(next, { flat });
    world.tell({ speed: SPEEDS[speed.value], playing });
    if (address === next && location.hash.length < 9) address = next;
  }
  world.graph.style = taste.style;
  wear();
  const theme = () => wear();
  addEventListener('themechange', theme);
  go(address);
  const draw = () => { world.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', theme); world.close(); };
}
