// Type or build a number, and watch that world live. The page World on the new engine: all settings come from its table.
import { LiveWorld, COLOURS, ENDS, MEANS } from './world.js';
import { views, seg } from './views.js';
import { menus, numbered, another, besides } from './life-menus.js';
import { limiting } from './life-limits.js';
import { timing } from './life-times.js';
import { keeping } from './life-keep.js';
import { afloat } from './afloat.js';
import { tip } from './rules.js';
import { hand } from './cousin-hand.js';
import { el, number } from './dom.js';

const FIRST = 'grown', SPEEDS = [1, 2, 4, 8, 16, 32, 64, 128, 256];
const CHARTS = [['agents', 'Agents'], ['links', 'Links'], ['births', 'Births per agent and step'], ['gini', 'Inequality (Gini)'], ['strategies', 'Kinds of mind'], ['median_age', 'Median age']];
const KINDS = { COLOURS: { ...COLOURS, trades: 'Kind of mind' }, ENDS: { ...ENDS, trades: ['the first kind', 'the other kind'] }, MEANS: { ...MEANS, mind: 'The same colour means the same mind.', trades: 'Two kinds of minds began here. The colour says which kind an agent has.' } };
const many = (n, word) => `${number(n)} ${word}${n === 1 ? '' : 's'}`;
/** Numbers of the old engine always answer a question that the new one does not ask. Its worlds could also be told in words. */
export const isOld = text => /^\s*(B1|B2|gol-1)\b/.test(text) || /^\s*\d{6}/.test(text) || /^[^O]*[PXLR][a-z]?\d/.test(text) && !text.includes('=') || /\b(contested|total_tokens|link_cost)=/.test(text);

export function show(page, [given]) {
  let address = '', playing = true, flat = false, frame = 0, history = {}, now = 0, known = null, table = null, limits = null, choice = null, trying = 0, log = false, rules = null, times = null, calmFor = 64, turns = 0;
  const canvas = el('canvas', { 'aria-label': 'The network of the world' }), count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' });
  const stage = el('div', { class: 'stage' }, canvas, count, told), wrong = el('p', { class: 'wrong', role: 'alert' });
  const field = el('input', { value: given || '', 'aria-label': 'The number of a world', spellcheck: 'false', autocomplete: 'off' });
  const play = el('button', { class: 'main', onclick: () => run(!playing) }, 'Pause');
  const small = el('button', { type: 'button', title: 'Pause', 'aria-label': 'Pause', onclick: () => run(!playing) }, '❚❚');
  const speed = el('input', { type: 'range', min: '0', max: String(SPEEDS.length - 1), value: '3', 'aria-label': 'Steps a second' }), speedText = el('span', { class: 'note' }, '8 steps a second');
  speed.addEventListener('input', () => { const s = SPEEDS[speed.value]; speedText.textContent = `${s} step${s > 1 ? 's' : ''} a second`; world.tell({ speed: s }); });
  const run = on => { playing = on; play.textContent = on ? 'Pause' : 'Play'; small.textContent = on ? '❚❚' : '▶'; small.title = on ? 'Pause' : 'Play'; small.setAttribute('aria-label', small.title); world.tell({ playing: on }); };
  const turn = el('button', { 'aria-pressed': 'false', title: 'Turns the network slowly', onclick: () => { const on = world.graph.spin = !world.graph.spin; turn.setAttribute('aria-pressed', String(on)); } }, 'Turn');

  /** Whether two kinds of minds began here. */
  const twoKinds = () => !known.rival.idle && known.rival.is !== '0';

  // ---- the diagrams
  const sparks = CHARTS.map(([key, label]) => { const b = el('b', {}, '–'), box = el('div', { class: 'line' }), ends = el('i'); return { key, b, box, ends, all: el('div', { class: 'spark' }, el('span', {}, label, ends), b, box) }; });
  function plot(s) {
    const list = history[s.key];
    if (!list) { s.box.replaceChildren(); s.b.textContent = '–'; s.ends.textContent = ''; return; }
    const values = list.map(p => p[1]), top = Math.max(...values, 1e-9), least = log ? Math.min(...values.filter(v => v > 0), top) : 0, from = list[0][0], span = Math.max(1, list.at(-1)[0] - from);
    // By doublings the least that is not nothing stands at the bottom.
    const high = v => log ? (v <= 0 ? 0 : top > least ? Math.log(v / least) / Math.log(top / least) : 1) : v / top;
    s.b.textContent = number(values.at(-1), 3);
    s.box.innerHTML = `<svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true"><path d="M${list.map(p => `${((p[0] - from) / span * 100).toFixed(2)} ${(29 - high(p[1]) * 27).toFixed(2)}`).join('L')}"/></svg>`;
    s.ends.textContent = log ? ` from ${number(least, 3)} to ${number(top, 3)}` : '';
  }
  const scale = seg([[false, 'Even'], [true, 'By doublings']], false, on => { log = on; sparks.forEach(plot); }, 'How the diagrams measure height');
  const timesBox = el('div', { class: 'panel' });

  // ---- the world
  const world = new LiveWorld(canvas, { engine: './life-worker.js', on: {
    opened: (a, _, d) => {
      calmFor = d.calmFor;
      program.hidden = lines.hidden = !d.lines;
      lines.textContent = `${d.lines.toLocaleString('en-US')} lines of code`;
    },
    wrong: w => { wrong.textContent = `The engine stopped: ${w}`; },
    draw: d => {
      now = d.step;
      if (world.rings) view.explain();
      count.replaceChildren('step ', el('b', {}, d.step.toLocaleString('en-US')), '   agents ', el('b', {}, d.n.toLocaleString('en-US')), '   links ', el('b', {}, (d.links.length / 2).toLocaleString('en-US')));
      if (d.n < 1) told.textContent = `Everybody died, at step ${d.step.toLocaleString('en-US')}.`;
      else if (d.n < 2) told.textContent = 'The world died: only one agent is left.';
      else if (d.still >= calmFor) told.textContent = `The world stands still: nothing has happened for ${calmFor} steps.`;
    },
    jumped: () => { told.textContent = ''; },
    heavy: h => { run(false); told.textContent = h.links > 5e5 ? `Stopped, because the world has ${h.links.toLocaleString('en-US')} links now, and that makes a browser slow. “Play” goes on.` : `Stopped, because one step took ${(h.ms / 1000).toFixed(1)} seconds. “Play” goes on.`; },
    net: net => hand(address, net),
    program: text => { const a = el('a', { href: URL.createObjectURL(new Blob([text], { type: 'text/x-python' })), download: `graph-of-life-${address.replace(/[^\w.-]/g, '_')}.py` }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); },
    lives: (r, step) => {
      for (const s of sparks) {
        if (r[s.key] === undefined) continue;
        const list = history[s.key] ||= [];
        list.push([step, r[s.key]]);
        if (list.length > 400) list.splice(0, list.length, ...list.filter((_, i) => i % 2));
        plot(s);
      }
      if (r.times) times?.add(step, r.times);
    },
  } });
  world.graph.steer(i => { const a = world.pickAt(i); told.textContent = a ? `${many(a.tokens, 'token')}, ${many(a.links, 'link')}, born ${many(a.age, 'step')} ago, this mind for ${many(a.mindAge, 'step')}${twoKinds() ? `, ${['the first', 'the other'][a.trade]} kind of mind` : ''}` : ''; });

  const program = el('button', { type: 'button', hidden: true, title: 'The whole world as one Python program, to read, to run and to change', onclick: () => world.tell({ program: true }) }, 'Download as Python'), lines = el('span', { class: 'note', hidden: true });
  const cousin = el('button', { type: 'button', title: 'Which graph made from points in a box looks most like this network, as it stands now?', onclick: () => world.tell({ net: true }) }, 'Find its 3DWorldGen cousin');
  const learn = el('a', { class: 'button', title: 'One step of this world in slow motion, in words and as a program' }, 'Learn how it works');
  const keep = keeping(() => ({ number: address, step: now }));

  // The clerk reads every number before it is played. So the open world lives on until the next one is sure.
  const clerk = new Worker(new URL('./life-worker.js', import.meta.url), { type: 'module' });
  clerk.onmessage = ({ data }) => {
    if (data.table) build(data.table);
    if (data.any) { any.disabled = false; go(data.any); }
    if (data.fitted && data.turn === turns) open(data.fitted);
    if (data.wrong) refuse(data);
  };
  clerk.onerror = e => { wrong.textContent = `The engine could not start: ${e.message || 'this browser cannot run it'}`; };
  const any = el('button', { type: 'button', disabled: true, title: 'All rules by chance, within the limits you set with ⚄', onclick: () => {
    any.disabled = true; wrong.replaceChildren();
    clerk.postMessage({ any: address || FIRST, limits: limits.now(), luck: crypto.getRandomValues(new Uint32Array(1))[0] });
  } }, '⚄ Random world');
  const view = views([world], [stage], KINDS), help = el('span'), settings = el('div', { class: 'settings' });
  // The number and its buttons stay at the top, whatever is read further down.
  const top = el('div', { class: 'top' },
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); go(field.value.trim()); } }, field, help,
      el('button', { class: 'main' }, 'Open'), any,
      el('button', { type: 'button', title: 'The same rules with other luck', onclick: () => known && go(`${address};seed=${BigInt(known.seed.is) + 1n}`) }, 'Next seed'),
      el('button', { type: 'button', title: 'Change one rule by chance', onclick: () => { trying = 8; anyChange(); } }, 'Change one rule')),
    wrong);
  const float = afloat(stage, top, [small]);
  page.append(
    el('div', { class: 'head' }, el('h1', {}, 'World')), top,
    el('div', { class: 'desk' },
      el('div', {}, float.perch,
        el('div', { class: 'row controls' },
          el('div', { class: 'row' }, play, el('button', { onclick: () => { run(false); world.tell({ step: 1 }); } }, 'One step'), el('button', { onclick: () => { told.textContent = `Playing on to step ${(now + 1000).toLocaleString('en-US')} …`; world.tell({ jump: now + 1000 }); } }, 'Skip 1,000 steps'), speed, speedText),
          el('div', { class: 'row' }, seg([[false, '3D'], [true, '2D']], false, f => { flat = f; go(address); }), turn, el('button', { onclick: () => world.graph.home() }, 'Fit'), el('button', { onclick: () => stage.requestFullscreen?.() }, 'Full screen'))),
        el('div', { class: 'row controls' }, view.colours, view.styles),
        el('div', { class: 'row controls' }, view.looks, view.legend),
        view.means,
        el('div', { class: 'row take' }, cousin, learn, keep.button, program, lines), keep.form),
      el('div', { class: 'side' }, el('div', { class: 'panel sparks' }, el('div', { class: 'spark-scale' }, scale), sparks.map(s => s.all)), timesBox)),
    settings);

  /** Once the engine has told which settings there are. */
  function build(t) {
    if (table) return;
    table = t;
    limits = limiting(table); rules = menus(table, change, limits); times = timing(table.phases);
    help.replaceWith(numbered(table));
    timesBox.append(times.box);
    const questions = tip('The large questions', () => [el('b', {}, 'The large questions'), el('p', {}, 'Whether a phase is not played at all is one of the answers.'), el('ul', {}, table.large.map(n => table.settings.find(s => s.name === n)).map(s => el('li', {}, el('span', {}, table.groups[s.group].title), s.ask)))]);
    settings.append(el('h2', {}, 'The rules'),
      el('div', { class: 'before' }, rules.first, el('div', { class: 'chance' }, limits.list, limits.box, el('p', { class: 'note' }, `In a random world the ${table.large.length} large questions `, questions, ' are answered first, and every combination of their answers comes equally often. Then every answer of all other menus comes equally often. With ⚄ beside a menu you can exclude answers, or give them weights: one with × 5 comes five times as often as one with × 1. If every number came equally often instead, nearly all worlds would have brains, because brains have the most settings.'))),
      rules.order, rules.columns);
    limits.show();
    any.disabled = false;
  }
  /** A new value for a setting. Without a setting a whole other world is meant, and it keeps its size and its seed. */
  function change(s, value, text, said) {
    if (!s) return go(`${value};tokens=${known.tokens.is},seed=${known.seed.is}`);
    go(`${address};${s.name}=${value}`, { s, said: said || (text ? `“${s.ask.replace('?', '')}” is now “${text}”.` : '') });
  }
  function anyChange() { if (!known) return; const one = another(table, known); go(`${address};${one.s.name}=${one.value}`, one); }
  function go(next, made = null) {
    wrong.replaceChildren();
    if (isOld(next)) return old(next);
    choice = made;
    clerk.postMessage({ fit: next, turn: ++turns });
  }
  /** Plays a world that the clerk has read. */
  function open({ address: number, told: is }) {
    trying = 0; address = number; field.value = number;
    learn.href = `#/learn/${number}`;
    history = {}; sparks.forEach(plot); times.clear();
    told.textContent = choice ? [choice.said, besides(table, known, is, choice.s)].filter(Boolean).join(' ') : '';
    choice = null; known = is;
    rules.fill(is);
    view.trades(twoKinds());
    if (decodeURIComponent(location.hash) !== `#/world/${number}`) window.history.replaceState(null, '', `#/world/${number}`);
    world.open(number, { flat });
    world.tell({ speed: SPEEDS[speed.value], playing });
  }
  function refuse({ wrong: why, turn: of }) {
    if (of === undefined) any.disabled = false;
    else if (of !== turns) return;
    // A setting changed by chance may not fit the others. Then another one is tried.
    if (trying-- > 0) return anyChange();
    if (known) rules.fill(known); else go(FIRST);
    wrong.textContent = of === undefined ? why : `This makes no world: ${why}.`;
  }
  /** Links from before still lead somewhere. */
  function old(text) {
    if (known) field.value = address; else go(FIRST);
    wrong.replaceChildren('This number is from the old engine. The new one asks other questions, so it cannot read it. ', el('a', { href: `#/old-world/${text}` }, 'Open it on the old page'));
  }
  view.wear();
  addEventListener('themechange', view.wear);
  clerk.postMessage({ table: true });
  go(given || FIRST);
  const draw = () => { world.graph.draw(); frame = requestAnimationFrame(draw); };
  frame = requestAnimationFrame(draw);
  return () => { cancelAnimationFrame(frame); removeEventListener('themechange', view.wear); clerk.terminate(); float.close(); world.close(); };
}
