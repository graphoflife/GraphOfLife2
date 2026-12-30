// One step of any world: in slow motion, in simple words, and as a Python program. The page Learn on the new engine.
// The engine plays a small copy of the world and says what its phases mean (engine/src/life/story.rs), so nothing about a rule stands here.
import { menus, numbered, another, besides as changed, sign, TURNS } from './life-menus.js';
import { limiting, nth } from './life-limits.js';
import { LifeSlow } from './life-slow.js';
import { happened, answers, besides, pieces, belongs, code } from './life-said.js';
import { isOld } from './page-life.js';
import { seg } from './views.js';
import { afloat } from './afloat.js';
import { el } from './dom.js';

const FIRST = 'start', PACES = [[4.6, 'slow'], [2.8, 'normal'], [1.4, 'fast']];
const IDEA = [
  ['A network', 'Every point is an agent. It knows only the agents it is linked to.'],
  ['Tokens', 'Agents hold tokens. They are food, money and power in one. None gets lost: each is with an agent, on the ground, in a link, on its way, or outside of the world.'],
  ['One phase after the other', 'A step is a list of phases, and every world has a list of its own. The same phase follows the same rules for everybody.'],
  ['Minds that are copied', 'Agents decide with a mind. A child gets a copy, now and then with a mistake. Nobody trains it. What survives, survives.'],
];
const large = text => text.replace(/^./, c => c.toUpperCase());

export function show(page, [given]) {
  const route = location.hash.split('/')[1], home = route === 'life-learn' ? 'life' : 'world';
  let table = null, known = null, address = '', world = null, film = [], at = { step: 0, k: 0 }, playing = false, timer = 0, pace = 2.8, turns = 0, trying = 0, choice = null, shut = false, limits = null, rules = null, all = [], whole = '', full = false;

  const canvas = el('canvas', { role: 'img', 'aria-label': 'A small network. The text beside it says what happens in it.' }), count = el('div', { class: 'count' }), told = el('div', { class: 'told', role: 'status' });
  const stage = el('div', { class: 'stage' }, canvas, count, told), slow = new LifeSlow(canvas), wrong = el('p', { class: 'wrong', role: 'alert' });
  const field = el('input', { value: given || '', 'aria-label': 'The number of a world', spellcheck: 'false', autocomplete: 'off' });
  const live = el('a', { class: 'button', href: `#/${home}` }, 'Watch it live');
  const play = el('button', { class: 'main', onclick: () => run(!playing) }, '▶ Play'), small = el('button', { type: 'button', title: 'Play', 'aria-label': 'Play', onclick: () => run(!playing) }, '▶');
  const speed = el('select', { 'aria-label': 'How fast', onchange: () => { pace = +speed.value; } }, PACES.map(([v, t]) => el('option', { value: String(v), selected: v === pace }, t)));
  const spin = el('button', { hidden: true, 'aria-pressed': 'false', title: 'Turns the network slowly', onclick: () => { slow.spin = !slow.spin; spin.setAttribute('aria-pressed', String(slow.spin)); slow.wake(); } }, 'Turn');
  const list = el('ol', { class: 'phases' }), copy = el('p', { class: 'note copy' });
  const title = el('h2'), when = el('p', { class: 'note when' }), scenes = el('ol', { class: 'scenes' }), say = el('p', { class: 'say' }), what = el('p', { class: 'what', 'aria-live': 'polite' }), rows = el('dl', { class: 'answers' }), off = el('details', { class: 'off-rules' }), panel = el('section', { class: 'panel now' }, title, when, scenes, say, what, el('h3', {}, 'The rules for this'), rows, off);
  const lines = el('span', { class: 'note' }), text = el('pre', { class: 'code', tabindex: '0', 'aria-label': 'The program' }), hint = el('p', { class: 'note' });
  const get = el('button', { type: 'button', disabled: true, title: 'The whole world as one Python program, to read, to run and to change', onclick: () => {
    const a = el('a', { href: URL.createObjectURL(new Blob([whole], { type: 'text/x-python' })), download: `graph-of-life-${address.replace(/[^\w.-]/g, '_')}.py` });
    a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  } }, 'Download as Python');
  const others = el('div', { class: 'others' }), settings = el('div', { class: 'settings' });

  // ---- the engine: one worker reads numbers, plays the small copies and writes the programs
  const clerk = new Worker(new URL('./life-worker.js', import.meta.url), { type: 'module' });
  clerk.onmessage = ({ data }) => {
    if (shut) return;
    if (data.table) build(data.table);
    if (data.any) { any.disabled = false; go(data.any); }
    if (data.learned && data.turn === turns) open(data.learned);
    if (data.wrong) refuse(data);
  };
  clerk.onerror = e => { wrong.textContent = `The engine could not start: ${e.message || 'this browser cannot run it'}`; };
  const any = el('button', { type: 'button', disabled: true, title: 'All rules by chance, within the limits you set with ⚄', onclick: () => {
    any.disabled = true; wrong.replaceChildren();
    clerk.postMessage({ any: address || FIRST, limits: limits.now(), luck: crypto.getRandomValues(new Uint32Array(1))[0] });
  } }, '⚄ Random world');
  const help = el('span'), top = el('div', { class: 'top' },
    el('form', { class: 'address', onsubmit: e => { e.preventDefault(); go(field.value.trim()); } }, field, help, el('button', { class: 'main' }, 'Open'), any,
      el('button', { type: 'button', title: 'Change one rule by chance', onclick: () => { trying = 8; anyChange(); } }, 'Change one rule'), live), wrong);
  const float = afloat(stage, top, [small]);
  const step = by => el('button', { title: by < 0 ? 'One step back' : 'One step on', onclick: () => jump(at.step + by) }, by < 0 ? '« Step' : 'Step »');
  page.append(el('div', { class: 'head' }, el('h1', {}, 'Learn')), el('p', { class: 'lead' }, 'Take any world and follow one step of it: in slow motion, in words, and as a program.'), top, list,
    el('div', { class: 'desk' },
      el('div', { class: 'see' }, float.perch,
        el('div', { class: 'row controls' },
          el('div', { class: 'row' }, step(-1), el('button', { title: 'The picture before', onclick: () => { run(false); move(-1); } }, '‹ Back'), play, el('button', { title: 'The next picture', onclick: () => { run(false); move(1); } }, 'Next ›'), step(1)),
          el('div', { class: 'row' }, speed, seg([[false, '3D'], [true, '2D']], true, flat => { slow.shape(flat); spin.hidden = flat; }), spin)),
        el('p', { class: 'note keys' }, el('span', {}, el('i', { class: 'agent' }, '7'), 'an agent with 7 tokens, its colour is its mind'), el('span', {}, el('i', { class: 'token' }), 'tokens that lie somewhere or are on their way'), el('span', {}, el('i', { class: 'ground' }), 'on the ground'), el('span', {}, el('i', { class: 'new' }), 'new'), el('span', {}, el('i', { class: 'gone' }), 'going')),
        copy),
      panel,
      el('section', { class: 'panel program' }, el('h2', {}, 'As a program'), el('div', { class: 'row' }, seg([[false, 'This phase'], [true, 'The whole program']], false, f => { full = f; print(true); }, 'How much of the program'), get, lines), hint, text)),
    others,
    el('details', { class: 'change' }, el('summary', {}, 'Change the rules'), settings),
    el('div', { class: 'cards' }, IDEA.map(([h, t]) => el('div', { class: 'panel' }, el('h2', {}, h), el('p', {}, t)))));

  canvas.addEventListener('click', e => {
    const box = canvas.getBoundingClientRect(), id = slow.pick(e.clientX - box.left, e.clientY - box.top), now = picture();
    if (!id || !now) { told.textContent = ''; return; }
    const a = now.agents.find(a => a[0] === id), links = now.links.filter(l => l[0] === id || l[1] === id).length, alike = now.agents.filter(b => b[3] === a[3]).length - 1;
    told.textContent = `${a[1]} token${a[1] === 1 ? '' : 's'}, ${links} link${links === 1 ? '' : 's'}. ${alike ? `${alike} other${alike === 1 ? ' has' : 's have'} the same mind.` : 'Nobody else has this mind.'}`;
  });

  function build(t) {
    if (table) return;
    table = t;
    limits = limiting(table); rules = menus(table, change, limits);
    help.replaceWith(numbered(table));
    settings.append(el('div', { class: 'before' }, rules.first, el('div', { class: 'chance' }, limits.list)), rules.order, rules.columns);
    limits.show();
    any.disabled = false;
  }
  function change(s, value, name, said) {
    if (!s) return go(`${value};tokens=${known.tokens.is},seed=${known.seed.is}`);
    go(`${address};${s.name}=${value}`, { s, said: said || (name ? `“${s.ask.replace('?', '')}” is now “${name}”.` : '') });
  }
  function anyChange() { if (!known) return; const one = another(table, known); go(`${address};${one.s.name}=${one.value}`, one); }
  function go(next, made = null) {
    wrong.replaceChildren();
    if (isOld(next)) return old(next);
    choice = made;
    clerk.postMessage({ learn: next, turn: ++turns });
  }
  function refuse({ wrong: why, turn: of }) {
    if (of === undefined) any.disabled = false; else if (of !== turns) return;
    // A setting changed by chance may not fit the others. Then another one is tried.
    if (trying-- > 0) return anyChange();
    if (known) rules.fill(known); else go(FIRST);
    wrong.textContent = of === undefined ? why : `This makes no world: ${why}.`;
  }
  function old(number) {
    if (known) field.value = address; else go(FIRST);
    wrong.replaceChildren('This number is from the old engine. The new one asks other questions, so it cannot read it. ', el('a', { href: `#/old-world/${number}` }, 'Open it on the old page'));
  }

  function open(next) {
    run(false);
    trying = 0;
    told.textContent = choice ? [choice.said, changed(table, known, next.told, choice.s)].filter(Boolean).join(' ') : '';
    choice = null;
    world = next; known = next.told; address = next.address; film = next.film.filter(s => s.pictures.length); whole = next.program;
    all = pieces(whole);
    field.value = address; live.href = `#/${home}/${address}`;
    if (decodeURIComponent(location.hash) !== `#/${route}/${address}`) history.replaceState(null, '', `#/${route}/${address}`);
    rules.fill(known);
    lines.textContent = `${code(whole).toLocaleString('en-US')} lines of code`;
    get.disabled = false;
    shrunk();
    others.replaceChildren(...besides(table, known).map(g => el('section', { class: 'panel' }, el('h2', {}, g.title), ...told_(g.names))));
    list.replaceChildren(...world.parts.map((p, k) => el('li', {}, el('button', { type: 'button', 'data-phase': p.phase || 'rest', onclick: () => { run(false); find(p.beat); } }, el('b', {}, String(k + 1)), p.title, p.every > 1 && el('small', {}, nth(p.every))))));
    // It opens where most has something to show.
    const rich = film.map(s => new Set(s.pictures.filter((p, k) => seen(s, k)).map(p => p.scene)).size);
    at = { step: Math.max(0, rich.indexOf(Math.max(...rich))), k: 0 };
    if (!film.length) { wrong.textContent = 'There is no step to show: this world is over before it begins.'; return; }
    slow.start(film[at.step].before);
    look();
  }
  /** What the small copy has less of than the world itself. */
  function shrunk() {
    const less = world.less, both = name => known[name].is === less[name].is, begin = `${less.founders.is.startsWith('1:') ? Math.floor(less.tokens.is / less.founders.is.slice(2)) : less.founders.is} agents and ${less.tokens.says} tokens at the start`;
    const more = table.settings.filter(s => !['founders', 'tokens', 'seed', 'ring'].includes(s.name) && !less[s.name].idle && !both(s.name)).map(s => `“${s.ask.replace('?', '')}”: ${less[s.name].says} in place of ${known[s.name].says}`);
    copy.textContent = world.small === address ? `This is the world itself, with ${begin}.` : `The picture shows a small copy with the same rules, so that you can follow every token: ${begin}. ${more.length ? `Also smaller in it: ${more.join('; ')}. ` : ''}The words and the program are those of the world itself.`;
  }
  const row = r => el('div', { class: 'answer', 'data-rule': r.name }, el('dt', {}, r.ask), el('dd', {}, el('b', {}, large(r.answer)), r.about && el('span', {}, ` ${r.about}`)));
  const none = (box, rows) => { box.hidden = !rows.length; box.replaceChildren(el('summary', {}, rows.length === 1 ? 'One more rule says no' : `${rows.length} more rules say no`), el('dl', { class: 'answers' }, rows.map(row))); return box; };
  function told_(names) { const a = answers(table, known, names); return [el('dl', { class: 'answers' }, a.on.map(row)), none(el('details', { class: 'off-rules' }), a.off)]; }

  // ---- one picture
  const picture = () => film[at.step]?.pictures[at.k], prior = (s, k) => k ? s.pictures[k - 1] : { ...s.before, choices: [] };
  const middle = () => known.contest.is === '1' && !known.contest.idle || known.contest.is === '0';
  const seen = (s, k) => happened(prior(s, k), s.pictures[k], middle());
  function look() {
    clearTimeout(timer);
    const s = film[at.step], now = picture(), was = prior(s, at.k), part = world.parts.find(p => p.beat === now.beat), scene = world.scenes[now.scene];
    panel.dataset.phase = part.phase || 'rest';
    title.textContent = part.title;
    const how = part.turn ? 'turn' : 'once';
    when.replaceChildren(sign(how), `${TURNS[how][0]}. ${TURNS[how][1]}`, part.every > 1 ? ` This phase comes in ${nth(part.every)}.` : '');
    const mine = s.pictures.map((p, k) => ({ p, k })).filter(x => x.p.beat === now.beat);
    scenes.replaceChildren(...mine.map(({ p, k }) => el('li', {}, el('button', { type: 'button', 'aria-current': k === at.k && 'step', onclick: () => { run(false); at.k = k; look(); } }, world.scenes[p.scene].title))));
    say.textContent = scene.says;
    what.replaceChildren(el('b', {}, 'Here: '), happened(was, now, middle()) || 'nothing this time.');
    const a = answers(table, known, part.rules), about = new Set(scene.rules);
    rows.replaceChildren(...a.on.map(row));
    for (const r of rows.children) r.classList.toggle('here', about.has(r.dataset.rule));
    none(off, a.off);
    count.replaceChildren('step ', el('b', {}, String(s.step + 1)), `   picture `, el('b', {}, `${at.k + 1} of ${s.pictures.length}`), '   agents ', el('b', {}, String(now.agents.length)), '   links ', el('b', {}, String(now.links.length)));
    const here = new Set(s.pictures.map(p => p.beat));
    [...list.children].forEach((li, k) => { const p = world.parts[k], b = li.firstChild; b.toggleAttribute('aria-current', p === part); b.classList.toggle('quiet', !here.has(p.beat)); b.title = here.has(p.beat) ? '' : 'Not in this step'; });
    const on = list.querySelector('[aria-current]');
    if (on && list.scrollWidth > list.clientWidth) list.scrollLeft = on.parentNode.offsetLeft - list.offsetLeft - 40;
    print();
    slow.play(was, now, pace, { middle: middle() }, () => { if (playing) timer = setTimeout(() => move(1), 600); });
  }
  let printed = '';
  function print(anew = false) {
    const now = picture(), key = `${address} ${now?.beat} ${now?.scene === 'deal'} ${full}`;
    if (!now || printed === key && !anew) return;
    printed = key;
    // What is on its way is dealt out by a function of its own.
    const own = belongs(all, now.beat, now.scene === 'deal' ? ['settle'] : []), n = [...own].reduce((sum, p) => sum + code(p.text), 0);
    hint.textContent = own.size ? `${full ? 'What stands out belongs' : 'These'} ${full ? '' : `${n} lines belong `}to this phase alone.${full ? '' : ' What it shares with others stands in the whole program.'}` : 'This phase changes nothing in this world, so the program leaves it out.';
    text.replaceChildren(...(full ? all.flatMap(p => [el('span', { class: own.has(p) ? 'mine' : '' }, p.text), '\n']) : [[...own].map(p => p.text.trimEnd()).join('\n\n\n')]));
    text.hidden = !full && !own.size;
    const first = text.querySelector('.mine');
    text.scrollTop = first ? first.offsetTop - text.offsetTop - 30 : 0;
  }
  function move(by) {
    if (!film.length) return;
    const k = at.k + by, s = film[at.step];
    if (k >= 0 && k < s.pictures.length) at.k = k;
    else if (at.step + by < 0 || at.step + by >= film.length) { run(false); told.textContent = by > 0 ? (film.at(-1).pictures.at(-1).agents.length < 2 ? 'This little world has died.' : 'That was the last step kept.') : 'This is the first step.'; return; }
    else { at.step += by; at.k = by > 0 ? 0 : film[at.step].pictures.length - 1; }
    told.textContent = '';
    look();
  }
  function jump(to) { run(false); if (to < 0 || to >= film.length) return; at = { step: to, k: 0 }; told.textContent = ''; look(); }
  /** The next step from here on in which a phase comes. */
  function find(beat) {
    for (let k = 0; k < film.length; k++) {
      const step = (at.step + k) % film.length, first = film[step].pictures.findIndex(p => p.beat === beat);
      if (first >= 0) { at = { step, k: first }; told.textContent = ''; return look(); }
    }
    told.textContent = `“${world.parts.find(p => p.beat === beat).title}” does not come in the ${film.length} steps that are kept here.`;
  }
  function run(on) { playing = on; play.textContent = on ? '❚❚ Pause' : '▶ Play'; small.textContent = on ? '❚❚' : '▶'; small.title = on ? 'Pause' : 'Play'; small.setAttribute('aria-label', small.title); clearTimeout(timer); if (on) move(1); }

  const theme = () => slow.retheme(), keys = e => { if (e.target.closest?.('input, select, textarea, .beats, .code')) return; if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { run(false); move(e.key === 'ArrowRight' ? 1 : -1); } };
  addEventListener('themechange', theme);
  addEventListener('keydown', keys);
  slow.shape(true);
  clerk.postMessage({ table: true });
  go(given || FIRST);
  return () => { shut = true; run(false); clerk.terminate(); float.close(); slow.close(); removeEventListener('themechange', theme); removeEventListener('keydown', keys); };
}
