// Type or build a number, and watch that world live.
import { LiveWorld, ENDS } from './world.js';
import { views, seg } from './views.js';
import { BASELINE } from './law.js';
import { chance, beside } from './settings.js';
import { menus, numbered } from './menus.js';
import { limiting } from './limits.js';
import { afloat } from './afloat.js';
import { el, number } from './dom.js';

const SPEEDS = [1, 2, 4, 8, 16, 32, 64, 128, 256];
const CHARTS = [['agents', 'Agents'], ['links', 'Links'], ['births', 'Births per agent and step'], ['gini', 'Inequality (Gini)'], ['strategies', 'Kinds of mind'], ['median_age', 'Median age'], ['step_ms', 'Milliseconds per step']];

export function show(page, [given]) {
  const route = location.hash.split('/')[1] || 'world';
  let address = given || BASELINE, playing = true, flat = false, frame = 0, history = {};
  const canvas = el('canvas', { 'aria-label': 'The network of the world' });
  const count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' });
  const stage = el('div', { class: 'stage' }, canvas, count, told);
  const field = el('input', { value: address, 'aria-label': 'The number of a world', spellcheck: 'false' });
  const wrong = el('p', { class: 'wrong', role: 'alert' });
  const play = el('button', { class: 'main', onclick: () => run(!playing) }, 'Pause');
  const small = el('button', { type: 'button', title: 'Pause', 'aria-label': 'Pause', onclick: () => run(!playing) }, '❚❚');
  const speed = el('input', { type: 'range', min: '0', max: String(SPEEDS.length - 1), value: '3', 'aria-label': 'Steps a second' });
  const speedText = el('span', { class: 'note' }, '8 steps a second');
  speed.addEventListener('input', () => { const s = SPEEDS[speed.value]; speedText.textContent = `${s} step${s > 1 ? 's' : ''} a second`; world.tell({ speed: s }); });
  const run = on => { playing = on; play.textContent = on ? 'Pause' : 'Play'; small.textContent = on ? '❚❚' : '▶'; small.title = on ? 'Pause' : 'Play'; small.setAttribute('aria-label', small.title); world.tell({ playing: on }); };

  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns the network slowly', onclick: () => { const on = world.graph.spin = !world.graph.spin; turn.setAttribute('aria-pressed', String(on)); } }, 'Turn');
  const limits = limiting(), rules = menus(go, { limits });
  limits.show();
  let trying = 0;
  const sparks = CHARTS.map(([key, label]) => { const b = el('b', {}, '–'), box = el('div'); return { key, b, box, all: el('div', { class: 'spark' }, el('span', {}, label), b, box) }; });
  let now = 0;
  const world = new LiveWorld(canvas, { on: {
    opened: (a, now) => { trying = 0; address = a; field.value = a; wrong.textContent = ''; fits(now); fill(now); if (decodeURIComponent(location.hash) !== `#/${route}/${a}`) window.history.replaceState(null, '', `#/${route}/${a}`); },
    // A setting changed by chance may not fit the others. Then another one is tried.
    wrong: w => { if (trying-- > 0) anyChange(); else { told.textContent = ''; wrong.textContent = `These rules make no world: ${w}`; if (known) rules.fill(address, known); } },
    draw: d => {
      now = d.step;
      if (world.rings) view.explain();
      count.replaceChildren('step ', el('b', {}, d.step.toLocaleString('en-US')), '   agents ', el('b', {}, d.n.toLocaleString('en-US')), '   links ', el('b', {}, (d.links.length / 2).toLocaleString('en-US')));
      if (d.n > 1 && d.still > 1e9) told.textContent = `The world died out at step ${d.step.toLocaleString('en-US')}: only ${d.n} agents left.`;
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
  // A whole world by chance is drawn beside the page, so that the open one lives on until then.
  let drawer = null;
  const any = el('button', { type: 'button', title: 'All rules by chance, within the limits you set with ⚄', onclick: () => {
    drawer?.terminate();
    any.disabled = true; wrong.textContent = '';
    drawer = new Worker(new URL('./draw-worker.js', import.meta.url), { type: 'module' });
    const done = why => { drawer?.terminate(); drawer = null; any.disabled = false; if (why) wrong.textContent = why; };
    drawer.onmessage = ({ data }) => {
      done(data.wrong ? `No world could be drawn: ${data.wrong}` : data.failed && `No world was found that keeps to all your limits. Hard to bring together: ${data.failed.map(f => `“${f}”`).join(', ')}.`);
      if (data.address) go(data.address);
    };
    drawer.onerror = e => done(`No world could be drawn: ${e.message || 'the browser did not start it'}`);
    drawer.postMessage(limits.now());
  } }, '⚄ Random world');
  const view = views([world], [stage]);
  const box = el('div', { class: 'settings' }, el('h2', {}, 'The rules'), el('div', { class: 'before' }, rules.first, limits.list), el('div', { class: 'columns' }, rules.columns()));
  // The number and its buttons stay at the top, whatever is read further down.
  const top = el('div', { class: 'top' },
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); go(field.value.trim()); } }, field, numbered(),
      el('button', { class: 'main' }, 'Open'),
      any,
      el('button', { type: 'button', title: 'The same rules with other luck', onclick: () => known && go(`${address};seed=${+known.is.seed[0] + 1}`) }, 'Next seed'),
      el('button', { type: 'button', title: 'Change one rule by chance', onclick: () => { trying = 8; anyChange(); } }, 'Change one rule')),
    wrong);
  const float = afloat(stage, top, [small]);
  page.append(
    el('div', { class: 'head' }, el('h1', {}, 'World')),
    top,
    el('div', { class: 'desk' },
      el('div', {}, float.perch,
        el('div', { class: 'row controls' },
          el('div', { class: 'row' }, play, el('button', { onclick: () => { run(false); world.tell({ step: 1 }); } }, 'One step'), el('button', { onclick: () => { told.textContent = 'Playing on to step ' + (now + 1000) + ' …'; world.tell({ jump: now + 1000 }); } }, 'Skip 1,000 steps'), speed, speedText),
          el('div', { class: 'row' }, seg([[false, '3D'], [true, '2D']], false, f => { flat = f; go(address); }),
            turn, el('button', { onclick: () => world.graph.home() }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'),
            el('a', { id: 'toLearn', href: '#' }, 'How it works'), el('a', { id: 'toStructure', href: '#' }, 'See its structure'))),
        el('div', { class: 'row controls' },
          view.colours, view.styles),
        el('div', { class: 'row controls' }, view.looks, view.legend),
        view.means),
      el('div', { class: 'side' },
        el('div', { class: 'panel sparks' }, sparks.map(s => s.all)))),
    box);

  world.graph.steer(i => { const a = world.pickAt(i); told.textContent = a ? `${number(a.tokens)} tokens, ${a.links} links, born ${number(a.age)} steps ago, this mind for ${number(a.mindAge)}${trades() ? `, ${ENDS.trades[a.trade]}` : ''}` : ''; });

  // What the engine told about the world that is open.
  let known = null;
  const trades = () => known.is.trades[1] && known.is.trades[0] !== '0';
  function fill(told) {
    known = told;
    rules.fill(address, told);
    view.trades(trades());
    const learn = document.getElementById('toLearn');
    learn.hidden = !told.explained;
    if (told.explained) learn.href = `#/learn/${address}`;
    document.getElementById('toStructure').href = `#/structure/${address}`;
  }
  // A choice may change other menus too, or not go with the other rules. This says so.
  let choice = null;
  function fits(now) {
    if (choice) told.textContent = [choice.said, beside(known?.is, now.is, choice)].filter(Boolean).join(' ');
    choice = null;
  }
  function anyChange() {
    if (!known) return;
    const [next, one] = chance(address, known.is);
    go(next, { ...one, said: `Changed: “${one.row.label.replace('?', '')}” is now “${one.option.text}”.` });
  }
  function go(next, made) {
    history = {}; told.textContent = ''; choice = made || null;
    world.open(next, { flat });
    world.tell({ speed: SPEEDS[speed.value], playing });
  }
  view.wear();
  addEventListener('themechange', view.wear);
  go(address);
  const draw = () => { world.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', view.wear); drawer?.terminate(); float.close(); world.close(); };
}
