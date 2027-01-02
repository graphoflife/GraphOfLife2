// The page World on the new engine. Every setting of the engine's table stands in one menu. Every answer of every open menu makes a world that
// has it, from very different worlds, and a menu is locked where the engine says that it means nothing. The button "Random world" gives all
// answers of the large questions equally often, and any answer that is asked for. The browser plays every world like the laptop.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fire } from './page.mjs';
const { engine } = await import('../site/js/life-engine.js');
const { menus, another, besides, decided } = await import('../site/js/life-menus.js');
const { choices, clean, written, limiting, NONE, text, read } = await import('../site/js/life-limits.js');
const { isOld } = await import('../site/js/page-life.js');
const root = new URL('..', import.meta.url).pathname, life = process.env.LIFE || `${root}engine/target/release/life`;
const one = await engine(new Uint8Array(readFileSync(`${root}site/gol2.wasm`))), table = one.table(), from = performance.now();
const say = (...list) => execFileSync(life, list, { maxBuffer: 1e8 }).toString().trim();
const bad = new Set(), wrong = why => bad.add(why);
const fit = text => { try { return one.fit(text); } catch (e) { return { wrong: e.message }; } };
const by = Object.fromEntries(table.settings.map(s => [s.name, s]));
let state = 11;
const luck = () => { state = state + 0x6D2B79F5 | 0; let t = Math.imul(state ^ state >>> 15, 1 | state); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };

// ---- one table, and one menu for each setting
if (JSON.stringify(table) !== JSON.stringify(JSON.parse(say('page')))) wrong('the laptop and the browser have different tables');
let asked = null;
const page = menus(table, (s, value, text, said) => { asked = { s, value, text, said }; }, limiting(table));
const rows = [...page.order.querySelectorAll('.rule'), ...page.columns.querySelectorAll('.rule')], rowOf = s => rows.filter(r => r.querySelector('label').textContent === s.ask);
for (const s of table.settings) {
  if (s.kind !== 'order' && rowOf(s).length !== 1) wrong(`${s.name} has ${rowOf(s).length} menus`);
  if (table.settings.some(o => o !== s && o.ask === s.ask)) wrong(`two menus ask “${s.ask}”`);
  const says = s.answers.length ? s.answers.map(a => a.text) : s.says;
  if (new Set(says).size !== says.length || says.some(t => !t)) wrong(`the answers of ${s.name} are not clear: ${says}`);
}
if (rows.length !== table.settings.length - 1) wrong(`${rows.length} menus for ${table.settings.length} settings`);

// ---- every answer of every menu, as somebody would choose it
const starts = [...table.examples.map(e => e[2]), ...Array.from({ length: 40 }, (_, k) => one.any('start', '', k + 1))].map(a => `${a};tokens=1024`);
const FEW = new Set(['founders', 'ring', 'tokens']);
let chosen = 0, locked = 0, refused = 0, played = 0;
for (const start of starts) {
  const { address, told, wrong: why } = fit(start);
  if (why) { if (!/founder/.test(why)) wrong(`${start}: ${why}`); continue; }
  page.fill(told);
  for (const s of table.settings) {
    if (s.kind === 'order') continue;
    const row = rowOf(s)[0], select = row.querySelector('select') || row.querySelector('input'), now = told[s.name], values = choices(table, s).map(c => c.code).filter(c => c !== NONE);
    if (!!now.idle !== row.classList.contains('locked') || s.name !== 'seed' && !!now.idle !== !!select.hidden) wrong(`${address}: the menu of ${s.name} is ${now.idle ? 'open' : 'locked'}`);
    if (now.idle) {
      locked++;
      // In words the engine refuses it with the same reason, and as a wish it changes nothing.
      const v = values[Math.floor(luck() * values.length)];
      // One lock is opened by its own answer: if the dead leave their tokens on the ground, the table takes it that something may lie there.
      if (s.name === 'dead_to' && v === '2') continue;
      if (!fit(`${address},${s.name}=${v}`).wrong?.endsWith(now.idle)) wrong(`${address}: ${s.name} is locked, but the engine takes ${v}`);
      if (fit(`${address};${s.name}=${v}`).address !== address) wrong(`${address}: ${s.name} is locked, but ${v} makes another world`);
      continue;
    }
    if (s.name === 'seed') continue;
    if (select.value !== now.is) wrong(`${address}: the menu of ${s.name} shows ${select.value}, not ${now.is}`);
    for (const v of values) {
      select.value = v;
      asked = null;
      fire(select, 'change');
      if (asked?.s !== s || asked.value !== v) { wrong(`the menu of ${s.name} does not choose ${v}`); continue; }
      const next = fit(`${address};${asked.s.name}=${asked.value}`);
      if (next.wrong) { refused++; if (!FEW.has(s.name)) wrong(`${address}: ${s.name}=${v}: ${next.wrong}`); continue; }
      if (next.told[s.name].is !== v || next.told[s.name].idle) wrong(`${address}: ${s.name}=${v} gives ${next.address}`);
      if (fit(next.address).address !== next.address) wrong(`${next.address} has a second name`);
      if (typeof besides(table, told, next.told, s) !== 'string') wrong('what changed besides is not told');
      if (chosen++ % 11 === 0) { one.open(next.address); one.step([0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); played++; }
    }
    page.fill(told);
  }
  // "Change one rule": only what is open changes.
  for (let k = 0; k < 10; k++) {
    const { s, value } = another(table, told, luck), next = fit(`${address};${s.name}=${value}`);
    if (next.wrong ? !FEW.has(s.name) : next.told[s.name].is !== value) wrong(`${address}: ${s.name}=${value} by chance: ${next.wrong || next.address}`);
  }
  if (!['once', 'turn'].includes(decided(by.births, told)) || (decided(by.births, told) === 'turn') !== (told.birth_turns.is !== '0')) wrong(`${address}: the sign for births is wrong`);
}

// ---- the button "Random world"
const seen = {}, WORLDS = 6000;
for (let k = 0; k < WORLDS; k++) {
  const { told, address, wrong: why } = fit(one.any('start,tokens=3000', '', 1000 + k));
  if (why) { wrong(`a random world does not open: ${why}`); continue; }
  if (told.tokens.is !== '3000') wrong(`${address} has another size than the menu`);
  for (const name of table.large) {
    const phase = table.phases.find(p => p.large === name), gone = phase && !told.order.is.includes(phase.letter);
    if (name === 'minds' && told.minds.idle) continue;
    // Who has no link can only meet anybody.
    const answer = gone ? NONE : name === 'finds' && told.finds.idle ? '3' : told[name].is;
    (seen[name] ||= {})[answer] = (seen[name][answer] || 0) + 1;
  }
}
let least = 9, most = 0;
for (const name of table.large) {
  const all = choices(table, by[name]).map(c => c.code), sum = Object.values(seen[name]).reduce((a, b) => a + b, 0);
  for (const code of all) { const share = (seen[name][code] || 0) * all.length / sum; least = Math.min(least, share); most = Math.max(most, share); if (share < 0.75 || share > 1.25) wrong(`${name}=${code} came ${share.toFixed(2)} times as often as it should`); }
}
let wished = 0;
for (const s of table.settings) for (const { code, text } of choices(table, s)) {
  if (s.name === 'seed') continue;
  const none = code === NONE, limits = clean(table, { [s.name]: { not: choices(table, s).map(c => c.code).filter(c => c !== code), must: !none } });
  const { told, wrong: why } = fit(one.any('start', written(table, limits), wished));
  const phase = table.phases.find(p => p.large === s.name);
  if (why || (code === NONE ? told.order.is.includes(phase.letter) : told[s.name].idle || told[s.name].is !== code)) wrong(`a random world with “${text}” for ${s.name}: ${why || 'it has something else'}`);
  wished++;
}
for (let k = 0; k < 100; k++) {
  // Many limits at once, as many as fit into the inbox: some answers of all menus are excluded.
  const limits = clean(table, Object.fromEntries(table.settings.map(s => { const all = choices(table, s), stay = all[Math.floor(luck() * all.length)]; return [s.name, { not: all.filter(c => c !== stay && luck() < 0.3).map(c => c.code), ...k % 2 && { weights: Object.fromEntries(all.filter(() => luck() < 0.1).map(c => [c.code, [0.25, 2, 5][Math.floor(luck() * 3)]])) } }]; })));
  // Who has no link can only meet anybody. Limits that want the one without the other contradict each other.
  if (limits.seekers?.not.length === 3 && !limits.seekers.not.includes('3')) delete limits.finds;
  // Saved as text and loaded again they are the same, also if somebody put each on a line of its own.
  const again = [read(table, text(table, limits)), read(table, `# my limits\n${text(table, limits).replaceAll(';', '\r\n')}\r\n`)];
  if (again.some(r => r.odd.length || JSON.stringify(r.limits) !== JSON.stringify(limits))) wrong(`limits change when they are saved: ${text(table, limits)}`);
  const { told, wrong: why } = fit(one.any('start', written(table, limits), k));
  if (why) { wrong(`many limits: ${why}`); continue; }
  for (const s of table.settings) if (s.kind !== 'order' && !told[s.name].idle && limits[s.name]?.not.includes(told[s.name].is)) wrong(`${s.name}=${told[s.name].is} came, but it was excluded`);
}

// Nothing at all can be saved too. What is not known is told, and the rest is used.
const none = read(table, text(table, {})), some = read(table, 'births=1|77;nonsense=3;winner=1!');
if (Object.keys(none.limits).length || none.odd.length) wrong('no limits cannot be saved');
if (some.odd.length !== 2 || !some.limits.winner.must || some.limits.births.not.includes('1') || !some.limits.births.not.includes('2')) wrong(`a text that is partly unknown gives ${JSON.stringify(some)}`);
for (const nonsense of ['', '  \n', 'hello', '# only a remark', 'nonsense=3']) { let refused = false; try { read(table, nonsense); } catch { refused = true; } if (!refused) wrong(`“${nonsense}” is taken for limits`); }
let clash = ''; try { one.any('start', 'seekers=3;finds=0|1|2', 1); } catch (e) { clash = e.message; }
if (!clash.includes(by.seekers.ask)) wrong(`limits that contradict each other are told as “${clash}”`);
// A weight makes an answer more likely, is saved as text, and a broken one is told.
const heavy = read(table, 'births=1*5|2|3*1'), broken = read(table, 'births=1*x|2');
if (written(table, heavy.limits) !== 'births=1*5|2|3' || heavy.odd.length || broken.odd.length !== 1 || broken.limits.births.weights) wrong(`weights are read as ${JSON.stringify(heavy)} and ${JSON.stringify(broken)}`);
const often = { 1: 0, 2: 0, 3: 0 };
for (let k = 0; k < 2000; k++) often[fit(one.any('start', 'contest=1*5|2|3', 7000 + k)).told.contest.is]++;
for (const c of [2, 3]) if (!(often[1] / often[c] > 4 && often[1] / often[c] < 6.3)) wrong(`an answer with the weight 5 came ${(often[1] / often[c]).toFixed(1)} times as often`);
// The box on the page: a pasted text sets the limits, and a change by a dice stands in the text.
const mine = limiting(table), area = mine.box.querySelector('textarea'), button = mine.box.querySelectorAll('button')[0];
mine.show();
area.value = 'births=1;winner=1!'; fire(area, 'input'); fire(button, 'click');
if (mine.now().split(';').sort().join(';') !== 'births=1;winner=1!' || area.value !== mine.now()) wrong(`a pasted text gives ${mine.now()}`);

// ---- the browser plays like the laptop
let same = 0, shapes = 0;
for (let k = 0; k < 60; k++) {
  const { address, wrong: why } = fit(k < table.examples.length ? `${table.examples[k][2]};tokens=2000` : `${one.any('start', '', 5000 + k)};tokens=${[600, 1500, 3000][k % 3]}`);
  if (why) continue;
  one.open(address);
  const spent = Array(10).fill(0);
  while (one.gol.life_now() < 60 && one.gol.life_agents() > 1 && one.gol.life_links() < 60000) one.step(spent);
  const steps = one.gol.life_now(), here = one.state(), there = say('state', address, String(steps));
  if (here !== there) wrong(`${address} differs at step ${steps}: ${here} in the browser, ${there} on the laptop`);
  const d = one.draw(), r = one.read();
  // The shape beside the world is the one the lab writes down.
  if (k % 6 === 0 && d.n > 1) {
    const lab = JSON.parse(say('run', address, String(steps)).split('\n').findLast(l => l.includes('"shape"'))).shape, mine = one.shape(one.net());
    if (JSON.stringify(mine) !== JSON.stringify(lab)) wrong(`${address} has another shape in the browser`);
    shapes++;
  }
  if (d.n !== r.agents || d.links.length !== 2 * r.links || d.spots.some(Number.isNaN)) wrong(`${address}: the drawing does not fit the readings`);
  same++;
}

// ---- numbers from before
// A phase that came in some steps only is refused in words that say what to write now.
if (!fit('Ofb2n2.1d-F2m1-B0-H0-N0c0-K0p1-D0-W32-T4096-S1').wrong?.endsWith('Ofbnd')) wrong('a number with a rhythm is not refused with its reason');
for (const old of ['C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1', 'C4y6F2P0-B1H2-X2-L4K0-M4-T4096-S1', 'B2,contested=food,seed=3', 'B1', '321213222-g8-m2-u4-t4096-s1', 'C0B3H4-X4-L8-M8-T1000-S1']) if (!isOld(old)) wrong(`${old} is not known as an old number`);
for (const now of [...starts, 'start', 'river,price=2', 'Ofbdfnd', 'start;contest=links']) if (isOld(now)) wrong(`${now} is taken for an old number`);

if (bad.size) { console.error([...bad].slice(0, 40).join('\n') + `\n${bad.size} in all`); process.exit(1); }
console.log(`${table.settings.length} settings, each in one place. ${chosen} choices from ${starts.length} worlds make a world that has them, ${refused} need more founders, ${locked} menus were locked for the engine's reason, ${played} worlds played a step.
${WORLDS} random worlds: each answer of the ${table.large.length} large questions came ${least.toFixed(2)} to ${most.toFixed(2)} times as often as it should, and each of ${wished} answers can be asked for.
${same} worlds are the same in the browser and on the laptop, and the shapes of ${shapes} of them. ${((performance.now() - from) / 1000).toFixed(0)} seconds`);
