// The idea, and one step of any world in slow motion, with the rules that this very world follows.
import { el } from './dom.js';
import { BASELINE, MINDS, parse, text } from './law.js';
import { menus } from './rules.js';
import { parts, program, rules } from './explain.js';
import { Slow, happened } from './slow.js';

const SMALL = { t: 96, f: 12, d: 0 }, STEPS = 24;
const PICKS = [[BASELINE, 'Close to the first Graph of Life'], ['402313050-g0-m3-u4-t4096-s2-e8-v1', 'Springs and veins: food in rivers'], ['323102000-g0-m2-u4-t4096-s1-n1', 'Heads count: two together beat the richest'], ['101103201-g8-m2-u4-t4096-s2', 'Rock, paper, scissors on links'], ['212303300-g0-m3-u4-t4096-s2', 'Blotto on links, a lottery'], ['321303221-g0-m3-u4-t4096-s2', 'Blotto on places'], ['301303101-g0-m1-u4-t4096-s1', 'The simplest minds'], ['000303010-g0-m2-u4-t4096-s1', 'No contest at all'], ['403103220-g0-m2-u4-t4096-s1', 'Food that runs downhill'], ['403204300-g0-m3-u4-t4096-s1-w7-y6', 'Two trades that feed each other']];
const IDEA = [
  ['A network', 'Every point is an agent. It knows only the agents it is linked to.'],
  ['Tokens', 'Agents hold tokens. Tokens are food, money and power in one, and their number never changes.'],
  ['One step after the other', 'In every step agents look, contest, have children, die, and move their links.'],
  ['Minds that are copied', 'A mind is a list of answers. A child gets a copy, now and then with a mistake. Nobody trains it. What survives, survives.'],
];
const KEEPS = ['The number of tokens never changes.', 'Agents see and change only what is around them. Two rules break this: only the largest piece lives on, and what wears off comes up at the springs.', 'There is no goal and no score. Nothing is rewarded but staying alive.', 'The same number gives the same world, to the last token, on every computer.'];

export function show(page, [given]) {
  let address = given || BASELINE, slow = null, step = 0, at = 0, list = [], playing = false, worker = null, timer = 0, shut = false;
  const canvas = el('canvas', { role: 'img', 'aria-label': 'A small world, one part of a step at a time' });
  const stage = new Slow(canvas);
  const where = el('div', { class: 'count' }), wrong = el('p', { class: 'wrong', role: 'alert' });
  const field = el('input', { 'aria-label': 'The number of a world', spellcheck: 'false' });
  const pick = el('select', { 'aria-label': 'Worlds to start with', onchange: () => { if (pick.value) open(pick.value); } });
  const rows = menus(open, { sizes: false });
  const list_ = el('ol', { class: 'parts' }), title = el('h3', {}), say = el('div', { class: 'say' }), what = el('p', { class: 'what', 'aria-live': 'polite' }), code = el('pre', { class: 'code' });
  const play = el('button', { class: 'main', onclick: () => run(!playing) }, 'Play');
  const speed = el('select', { 'aria-label': 'How fast' }, [['4.2', 'slow'], ['2.6', 'normal'], ['1.3', 'fast']].map(([v, t]) => el('option', { value: v, selected: v === '2.6' }, t)));
  const whole = el('pre', { class: 'code' }), mind = el('p', {}), live = el('a', { href: '#' }, 'Watch this world live');
  const copy = el('button', { type: 'button', onclick: async () => { try { await navigator.clipboard.writeText(whole.textContent); copy.textContent = 'Copied'; } catch { copy.textContent = 'Could not copy'; } setTimeout(() => { copy.textContent = 'Copy'; }, 1500); } }, 'Copy');

  page.append(el('h1', {}, 'Learn'), el('p', { class: 'lead' }, 'Simple agents on a network, following a few rules. What do they build when nobody tells them to build anything?'),
    el('div', { class: 'cards' }, IDEA.map(([h, t], k) => el('div', { class: 'panel' }, el('h2', {}, `${k + 1}  ${h}`), el('p', {}, t)))),
    el('h2', {}, 'One step, in slow motion'),
    el('p', { class: 'note' }, 'Choose any world. This plays its rules with the real engine, but with only 96 tokens and 12 agents at the start, so that you can follow every single token. So small a world often dies soon, so the first seed that lives on for a while is shown.'),
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); open(field.value.trim()); } }, pick, field, el('button', { class: 'main' }, 'Explain')), wrong,
    el('details', { class: 'panel change' }, el('summary', {}, 'Change its rules'), el('div', { class: 'rules' }, rows.digits, rows.others)),
    list_,
    el('div', { class: 'desk' },
      el('div', {}, el('div', { class: 'stage' }, canvas, where),
        el('div', { class: 'row controls' }, el('div', { class: 'row' }, el('button', { onclick: () => { run(false); move(-1); } }, 'Back'), play, el('button', { onclick: () => { run(false); move(1); } }, 'Next'), speed),
          el('div', { class: 'row' }, el('button', { onclick: () => jump(-1) }, 'Step before'), el('button', { onclick: () => jump(1) }, 'Step after'))),
        el('p', { class: 'note legend' }, 'The number in a circle is how many tokens the agent holds. Agents with the same colour have the same mind. ', el('span', {}, el('i', { class: 'token' }), ' tokens on their way'), el('span', {}, el('i', { class: 'new' }), ' new'), el('span', {}, el('i', { class: 'gone' }), ' going'))),
      el('div', { class: 'panel now' }, title, say, what, el('h4', {}, 'As a program'), code)),
    el('div', { class: 'pair-text' },
      el('div', { class: 'panel' }, el('h2', {}, 'The mind in this world'), mind),
      el('div', { class: 'panel' }, el('h2', {}, 'What always holds'), el('ul', {}, KEEPS.map(k => el('li', {}, k))))),
    el('details', { class: 'panel whole' }, el('summary', {}, 'The whole program for this world'), el('p', { class: 'note' }, 'Python, made for exactly these rules. Copy it, run it, change it. The site itself uses a much faster engine written in Rust; both follow the same rules, but chance falls differently.'), copy, whole),
    el('h2', {}, 'How this site works'),
    el('div', { class: 'prose' },
      el('p', {}, 'Every world has a number. The nine digits say which rules it follows, the rest which mind, how many tokens and which chance. The number is all it takes to play the world again, so worlds are not stored. Your browser plays them anew each time.'),
      el('p', {}, 'A laptop plays many worlds and keeps only their numbers and some measurements. The question is which rules build networks that get more complex the larger the world is. Each guess is written down before the worlds are played.'),
      el('ul', {}, [['world', 'World', 'watch any world live'], ['structure', 'Structure', 'zoom out from a network, beside one made by chance'], ['atlas', 'Atlas', 'all worlds played so far'], ['tree', 'Tree', 'the questions, guesses and answers'], ['notebook', 'Notebook', 'what was found'], ['lab', 'Lab', 'what is played now']].map(([h, n, t]) => el('li', {}, el('a', { href: `#/${h}` }, n), `: ${t}`)))));

  const reach = d => d.steps.map((s, k) => ({ k, n: s.frames.filter((f, i) => i && happened(s.frames[i - 1], f, rules(parse(address).law))).length }));
  function open(next) {
    run(false);
    wrong.textContent = '';
    worker?.terminate();
    const a = parse(next);
    worker = new Worker(new URL('./engine-worker.js', import.meta.url), { type: 'module' });
    worker.onerror = e => { wrong.textContent = e.message || 'The engine could not start.'; };
    worker.onmessage = ({ data }) => {
      if (shut) return;
      worker.terminate(); worker = null;
      if (data.wrong) { wrong.textContent = data.wrong; return; }
      slow = data.slow;
      // The engine sets digits without a meaning to 0 and says so in the address it gives back.
      const plain = parse(slow.address);
      address = text({ ...plain, t: a.t, s: a.s, f: 0 });
      wrong.textContent = a.d ? 'The trial behind this number is left out. This shows the law without it.' : '';
      history.replaceState(null, '', `#/learn/${address}`);
      field.value = address;
      rows.fill(address);
      pick.replaceChildren(el('option', { value: '' }, 'Worlds to start with'), ...PICKS.map(([v, t]) => el('option', { value: v, selected: v === address }, t)));
      live.href = `#/world/${address}`;
      list = parts(plain);
      whole.textContent = program(plain, slow.beats);
      about(plain);
      list_.replaceChildren(...list.map((p, k) => el('li', {}, el('button', { onclick: () => { run(false); go(k); } }, el('b', {}, String(k + 1)), ` ${p.title}`))));
      // Open where most of the parts have something to show.
      const best = reach(slow).reduce((x, y) => y.n > x.n ? y : x, { n: -1, k: 0 });
      step = best.k;
      stage.start(slow.steps[step].frames[0]);
      go(0);
    };
    worker.postMessage({ slow: text({ ...a, ...SMALL }), steps: STEPS });
  }

  function about(a) {
    const r = rules(a.law), kinds = r.contest === 1 ? slow.beats.length : 3;
    const seen = !r.fights ? 0 : [1, 3, 3 * kinds, 3 * kinds * (r.signals ? 3 : 1)][Math.min(a.m, 3)];
    const more = [r.stakes && 'how to treat its own place', r.flows && 'whether to dam its place', r.birth === 1 && 'whether to have a child', r.signals && a.m >= 3 && 'which signal to show', r.contest === 3 && r.decide === 2 && 'whether to join others against a place', r.child === 4 && 'which neighbours to link its child with', r.buys && 'whether to buy a link'].filter(Boolean);
    const join = l => l.length > 1 ? `${l.slice(0, -1).join(', ')} and ${l.at(-1)}` : l[0];
    mind.textContent = `Kind: ${MINDS[a.m]}. ${seen && a.m === 7 ? 'What to do to a neighbour stands in a list of rules. All begin with two, and a mistake can add one or take one away.' : seen && a.m === 6 ? 'It can tell thousands of situations with a neighbour, by the holdings and links of both.' : seen ? `It can tell ${seen === 1 ? 'only one situation' : `${seen} situations`} with a neighbour, and has one answer for each.` : 'There is nothing to decide about a neighbour here.'}${more.length ? ` It also decides ${join(more)}.` : ''} ${a.u >= 63 ? 'Copies are always exact, so nothing new ever comes in.' : `One copy in ${(2 ** a.u).toLocaleString('en-US')} has a mistake.`}`;
  }

  const frames = () => slow.steps[step].frames;
  function go(k) {
    clearTimeout(timer);
    at = k;
    const p = list[k], all = frames(), i = all.findIndex(f => f.part === p.part), now = all[i], was = i ? all[i - 1] : { ...now, moves: [] }, r = rules(parse(address).law);
    title.textContent = `${k + 1}  ${p.title}`;
    const beats = r.contest === 1 && p.part === 'settle' ? [slow.beats.flatMap((row, a) => row.flatMap((v, b) => v > 0 ? [`${a} beats ${b}`] : [])).join(', ') || 'No move beats another'].map(t => `In this game: ${t}. Otherwise nothing happens.`) : [];
    say.replaceChildren(...[...p.say, ...beats].map(t => el('p', {}, t)));
    what.replaceChildren(el('b', {}, 'Here: '), happened(was, now, r) || 'nothing this time.');
    code.textContent = p.code;
    where.replaceChildren('step ', el('b', {}, String(slow.steps[step].step)), '   agents ', el('b', {}, String(now.agents.length)), '   links ', el('b', {}, String(now.links.length)), '   tokens ', el('b', {}, '96'));
    [...list_.children].forEach((li, j) => { const f = all.findIndex(x => x.part === list[j].part); li.firstChild.toggleAttribute('aria-current', j === k); li.firstChild.classList.toggle('quiet', !!f && !happened(all[f - 1], all[f], r)); });
    list_.scrollLeft = list_.children[k].offsetLeft - list_.offsetLeft - 40;
    stage.play(was, now, { ...r }, +speed.value, () => { if (playing) timer = setTimeout(() => move(1), 700); });
  }
  function move(by) {
    if (!slow) return;
    if (at + by >= 0 && at + by < list.length) return go(at + by);
    if (step + by < 0 || step + by >= slow.steps.length) { run(false); return; }
    step += by;
    go(by > 0 ? 0 : list.length - 1);
  }
  function jump(by) { if (!slow || step + by < 0 || step + by >= slow.steps.length) return; run(false); step += by; go(0); }
  function run(on) { playing = on; play.textContent = on ? 'Pause' : 'Play'; clearTimeout(timer); if (on) move(1); }
  page.querySelector('.controls').append(live);

  const theme = () => stage.retheme();
  addEventListener('themechange', theme);
  open(address);
  return () => { shut = true; run(false); worker?.terminate(); stage.close(); removeEventListener('themechange', theme); };
}
