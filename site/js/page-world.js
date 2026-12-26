// Type or build a number, and watch that world live.
import { LiveWorld, ENDS } from './world.js';
import { views, seg } from './views.js';
import { DIGITS, BASELINE, parse, text } from './law.js';
import { menus } from './rules.js';
import { isFirst, parseFirst, textFirst, firstMenus, chance, SETTINGS } from './first.js';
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

  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns the network slowly', onclick: () => { const on = world.graph.spin = !world.graph.spin; turn.setAttribute('aria-pressed', String(on)); } }, 'Turn');
  const rules = menus(go), firsts = firstMenus(go);
  // Both kinds of worlds are remembered, so that the switch leads back to the last one.
  const last = { laws: BASELINE, first: 'B2,seed=1' };
  let trying = 0;
  const sparks = CHARTS.map(([key, label]) => { const b = el('b', {}, '–'), box = el('div'); return { key, b, box, all: el('div', { class: 'spark' }, el('span', {}, label), b, box) }; });
  let now = 0;
  const world = new LiveWorld(canvas, { on: {
    opened: a => { trying = 0; if (isFirst(a)) a = textFirst(parseFirst(a)); address = a; field.value = a; wrong.textContent = ''; fill(); if (decodeURIComponent(location.hash) !== `#/world/${a}`) window.history.replaceState(null, '', `#/world/${a}`); },
    // A setting changed by chance may not fit the others. Then another one is tried.
    wrong: w => { if (trying-- > 0) anyChange(); else { wrong.textContent = w; if (isFirst(address)) firsts.fill(address); } },
    draw: d => {
      now = d.step;
      if (world.rings) view.explain();
      count.replaceChildren('step ', el('b', {}, d.step.toLocaleString('en-US')), '   agents ', el('b', {}, d.n.toLocaleString('en-US')), '   links ', el('b', {}, (d.links.length / 2).toLocaleString('en-US')));
      if (isFirst(address)) { if (d.still) told.textContent = `The world died out at step ${d.step.toLocaleString('en-US')}: only ${d.n} agent${d.n > 1 ? 's' : ''} left.`; }
      else if (d.n < 2) told.textContent = 'The world died: one agent holds everything.';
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
  const view = views([world], [stage]);
  const family = seg([['laws', 'Our laws'], ['first', 'The first project']], isFirst(address) ? 'first' : 'laws', k => go(last[k]), 'Which rules');
  const familySays = el('span');
  const oursBox = el('div', { class: 'side' }, el('div', { class: 'panel' }, el('h2', {}, 'The law'), rules.digits), el('div', { class: 'panel' }, el('h2', {}, 'Mind, chance and size'), rules.others));
  const firstBox = el('div', { class: 'panel settings' }, el('h2', {}, 'All its settings'), firsts.all);
  page.append(
    el('div', { class: 'head' }, el('h1', {}, 'World')),
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); go(field.value.trim()); } }, field,
      el('button', { class: 'main' }, 'Open'),
      el('button', { type: 'button', title: 'A new seed for the same law', onclick: () => { if (isFirst(address)) { const a = parseFirst(address); a.seed++; go(textFirst(a)); return; } const a = parse(address); a.s++; go(text(a)); } }, 'Next seed'),
      el('button', { type: 'button', title: 'Change one rule by chance', onclick: () => { trying = 8; anyChange(); } }, 'Change one rule')),
    wrong,
    el('div', { class: 'desk' },
      el('div', {}, stage,
        el('div', { class: 'row controls' },
          el('div', { class: 'row' }, play, el('button', { onclick: () => { run(false); world.tell({ step: 1 }); } }, 'One step'), el('button', { onclick: () => { told.textContent = 'Playing on to step ' + (now + 1000) + ' …'; world.tell({ jump: now + 1000 }); } }, 'Skip 1,000 steps'), speed, speedText),
          el('div', { class: 'row' }, seg([[false, '3D'], [true, '2D']], false, f => { flat = f; go(address, true); }),
            turn, el('button', { onclick: () => world.graph.home() }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'),
            el('a', { id: 'toLearn', href: '#' }, 'How it works'), el('a', { id: 'toStructure', href: '#' }, 'See its structure'))),
        el('div', { class: 'row controls' },
          view.colours, view.styles),
        el('div', { class: 'row controls' }, view.looks, view.legend),
        view.means),
      el('div', { class: 'side' },
        el('div', { class: 'panel sparks' }, sparks.map(s => s.all)),
        el('div', { class: 'panel' }, el('h2', {}, 'Which rules'), family, el('p', { class: 'note' }, familySays)),
        oursBox, firstBox)));

  world.graph.steer(i => { const a = world.pickAt(i); told.textContent = a ? `${number(a.tokens)} tokens, ${a.links} links, born ${number(a.age)} steps ago, this mind for ${number(a.mindAge)}${!isFirst(address) && parse(address).y ? `, ${ENDS.trades[a.trade]}` : ''}` : ''; });

  function fill() {
    const first = isFirst(address);
    last[first ? 'first' : 'laws'] = address;
    [...family.children].forEach((b, k) => b.setAttribute('aria-pressed', String(first === (k === 1))));
    oursBox.hidden = first; firstBox.hidden = !first;
    document.getElementById('toLearn').hidden = first;
    familySays.textContent = first ? 'The algorithm of the first Graph of Life itself, with every setting it had. Its brains are neural nets, so these worlds play more slowly.' : 'Nine digits name a law. All combinations with a meaning are allowed.';
    (first ? firsts : rules).fill(address);
    view.trades(!first && parse(address).y > 0);
    document.getElementById('toStructure').href = `#/structure/${address}`;
    document.getElementById('toLearn').href = `#/learn/${address}`;
  }
  function change(k, v) { const a = parse(address); a.law = a.law.slice(0, k) + v + a.law.slice(k + 1); go(text(a)); }
  function anyChange() {
    if (!isFirst(address)) { oneDigit(); return; }
    const [a, name] = chance(parseFirst(address));
    go(textFirst(a));
    told.textContent = `Changed: ${SETTINGS.get(name)[1].toLowerCase()}`;
  }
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
  view.wear();
  addEventListener('themechange', view.wear);
  go(address);
  const draw = () => { world.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', view.wear); world.close(); };
}
