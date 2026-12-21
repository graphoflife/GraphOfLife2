// Type or build a number, and watch that world live.
import { LiveWorld, COLOURS } from './world.js';
import { DIGITS, MINDS, GAMES, BASELINE, parse, text } from './law.js';
import { el, number } from './dom.js';

const SPEEDS = [1, 2, 4, 8, 16, 32, 64, 128, 256];
const CHARTS = [['agents', 'Agents'], ['links', 'Links'], ['births', 'Births per agent and step'], ['gini', 'Inequality (Gini)'], ['strategies', 'Kinds of mind'], ['median_age', 'Median age']];

export function show(page, [given]) {
  let address = given || BASELINE, playing = true, flat = false, frame = 0, history = {};
  const canvas = el('canvas', { 'aria-label': 'The network of the world' });
  const count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' });
  const stage = el('div', { class: 'stage' }, canvas, count, told);
  const field = el('input', { value: address, 'aria-label': 'The number of a world', spellcheck: 'false' });
  const wrong = el('p', { class: 'wrong', role: 'alert' });
  const play = el('button', { class: 'main', onclick: () => run(!playing) }, 'Pause');
  const speed = el('input', { type: 'range', min: '0', max: String(SPEEDS.length - 1), value: '3', 'aria-label': 'Steps a second' });
  const speedText = el('span', { class: 'note' }, '8 steps a second');
  speed.addEventListener('input', () => { const s = SPEEDS[speed.value]; speedText.textContent = `${s} step${s > 1 ? 's' : ''} a second`; world.tell({ speed: s }); });
  const run = on => { playing = on; play.textContent = on ? 'Pause' : 'Play'; world.tell({ playing: on }); };

  const pickers = DIGITS.map(([letter, question, options], k) => {
    const s = el('select', { onchange: () => change(k, s.value) }, options.map((o, v) => el('option', { value: String(v) }, `${v}  ${o}`)));
    return el('label', {}, `${letter}  ${question}`, s);
  });
  const select = (name, label, options) => {
    const s = el('select', { onchange: () => { const a = parse(address); a[name] = +s.value; go(text(a)); } }, options.map(([v, t]) => el('option', { value: String(v) }, t)));
    return [name, s, el('label', {}, label, s)];
  };
  const others = [
    select('m', 'Mind', MINDS.map((m, i) => [i, m])),
    select('g', 'Game, where links are contested by moves', Array.from({ length: 51 }, (_, i) => [i, GAMES[i] ? `${i}  ${GAMES[i]}` : i])),
    select('u', 'A copied mind changes', [[63, 'never'], [2, 'one time in 4'], [3, 'one time in 8'], [4, 'one time in 16'], [5, 'one time in 32'], [6, 'one time in 64'], [8, 'one time in 256']]),
    select('t', 'Tokens', [256, 1024, 2048, 4096, 8192, 16384, 32768, 65536].map(t => [t, t.toLocaleString('en-US')])),
  ];
  const sparks = CHARTS.map(([key, label]) => { const b = el('b', {}, '–'), box = el('div'); return { key, b, box, all: el('div', { class: 'spark' }, el('span', {}, label), b, box) }; });
  const seg = (options, now, pick) => { const box = el('div', { class: 'seg', role: 'group' }); for (const [k, v] of options) box.append(el('button', { 'aria-pressed': String(k === now), onclick: e => { for (const b of box.children) b.setAttribute('aria-pressed', String(b === e.currentTarget)); pick(k); } }, v)); return box; };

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
            el('button', { onclick: () => world.graph.home() }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'),
            el('a', { id: 'toStructure', href: '#' }, 'See its structure'))),
        el('div', { class: 'row controls' },
          seg(Object.entries(COLOURS), 'wealth', c => { world.colour = c; world.paint(); }),
          seg([['solid', 'Balls'], ['glow', 'Glow'], ['rings', 'Rings']], 'solid', s => { world.graph.style = s; }))),
      el('div', { class: 'side' },
        el('div', { class: 'panel sparks' }, sparks.map(s => s.all)),
        el('div', { class: 'panel' }, el('h2', {}, 'The law'), pickers),
        el('div', { class: 'panel' }, el('h2', {}, 'Mind, game and size'), others.map(o => o[2])))));

  let now = 0;
  const world = new LiveWorld(canvas, { on: {
    opened: a => { address = a; field.value = a; wrong.textContent = ''; fill(); if (decodeURIComponent(location.hash) !== `#/world/${a}`) window.history.replaceState(null, '', `#/world/${a}`); },
    wrong: w => { wrong.textContent = w; },
    draw: d => {
      now = d.step;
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
  world.graph.steer(i => { const a = world.pickAt(i); told.textContent = a ? `${number(a.tokens)} tokens, ${a.links} links, born ${number(a.age)} steps ago, this mind for ${number(a.mindAge)}` : ''; });

  function fill() {
    const a = parse(address);
    pickers.forEach((p, k) => { p.querySelector('select').value = a.law[k]; });
    for (const [name, s] of others) { if (![...s.options].some(o => +o.value === a[name])) s.append(el('option', { value: String(a[name]) }, String(a[name]))); s.value = String(a[name]); }
    others[1][1].disabled = a.law[0] !== '1';
    document.getElementById('toStructure').href = `#/structure/${address}`;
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
  const theme = () => world.retheme();
  addEventListener('themechange', theme);
  go(address);
  const draw = () => { world.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', theme); world.close(); };
}
