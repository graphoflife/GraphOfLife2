// The page Learn on the new engine. For worlds drawn by chance: the pictures of a step end in the state that the world itself has after it, also as the
// laptop plays it with nobody watching. In every picture all tokens add up, and those that moved lead from the picture before to this one. Every phase
// has a picture and words, every rule of a world is told somewhere, and what the page draws and says never breaks down.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import './page.mjs';
const { engine } = await import('../site/js/life-engine.js');
const { purses, pair } = await import('../site/js/life-slow.js');
const { happened, answers, besides, pieces, belongs, code } = await import('../site/js/life-said.js');
const root = new URL('..', import.meta.url).pathname, life = process.env.LIFE || `${root}engine/target/release/life`, WORLDS = +(process.env.WORLDS || 260), STEPS = 6;
const wasm = new Uint8Array(readFileSync(`${root}site/gol2.wasm`)), one = await engine(wasm), alone = await engine(wasm), table = one.table(), from = performance.now();
const say = (...list) => execFileSync(life, list, { maxBuffer: 1e8 }).toString().trim();
const bad = new Set(), wrong = why => bad.add(why), short = name => Number(BigInt(name) >> 12n);
const scenes = new Set(), phases = new Set();
let steps = 0, pictures = 0, copies = 0;

/** What a picture shows of agents and links, as one text: name, tokens, what lies there, and all neighbours. */
const shown = (p, ground) => {
  const near = new Map(p.agents.map(a => [a[0], []]));
  for (const [a, b] of p.links) { near.get(a).push(b); near.get(b).push(a); }
  return p.agents.map(a => [a[0], a[1], ...ground ? [a[2]] : [], ...near.get(a[0]).sort((x, y) => x - y)].join(' ')).sort().join('\n');
};
const real = (number, step, ground) => say('whole', number, String(step)).split('\n').filter(Boolean).map(l => { const [name, tokens, ...rest] = l.split(' '), lies = ground ? [rest.shift()] : []; return [short(name), tokens, ...lies, ...rest.map(short).sort((x, y) => x - y)].join(' '); }).sort().join('\n');

for (let k = 0; k < WORLDS; k++) {
  const start = k < table.examples.length ? table.examples[k][2] : one.any('start', '', 7000 + k);
  let number;
  try { number = one.fit(`${start};tokens=${[60, 96, 200][k % 3]};founders=${[8, 12, 40][k % 3]};ring=2`).address; } catch (e) { wrong(`${start}: ${e.message}`); continue; }
  const l = one.learn(number), ground = l.told.dead_to.is === '2' && !l.told.dead_to.idle || ['tax_to', 'income_to', 'lost_to', 'upkeep_to', 'price_to'].some(n => l.told[n].is === '2' && !l.told[n].idle), tokens = +l.told.tokens.is;
  const film = one.film(number, STEPS);
  if (film.length && JSON.stringify(film) !== JSON.stringify(JSON.parse(say('film', number, String(STEPS))))) wrong(`${number}: the laptop makes other pictures`);

  // ---- the pictures
  alone.open(number);
  for (const [n, s] of film.entries()) {
    const where = `${number}, step ${s.step + 1}`;
    alone.step(Array(10).fill(0));
    if (s.state !== alone.state()) wrong(`${where}: with somebody watching the world goes another way`);
    const last = s.pictures.at(-1) || s.before;
    // Every step in the browser, and the first and the last one also on the laptop.
    const d = alone.draw(), has = Array.from({ length: d.n }, (_, i) => d.spots[i * 10 + 3]).sort((a, b) => a - b);
    if (d.n !== last.agents.length || d.links.length !== 2 * last.links.length || has.join() !== last.agents.map(a => a[1]).sort((a, b) => a - b).join()) wrong(`${where}: the last picture is not the world after the step`);
    if ((n === 0 || n === film.length - 1) && shown(last, ground) !== real(number, s.step + 1, ground)) wrong(`${where}: the last picture is not the world of the laptop`);
    if (last.air.length || last.laid.length || last.pots.length) wrong(`${where}: tokens are still on their way when the step is over`);
    if (n && shown(s.before, true) !== shown(film[n - 1].pictures.at(-1) || film[n - 1].before, true)) wrong(`${where}: it does not begin where the step before ended`);
    let was = { ...s.before, choices: [] };
    for (const p of s.pictures) {
      const at = `${where}, ${p.scene}`, before = purses(was), after = purses(p), sum = [...after.values()].reduce((t, x) => t + x.n, 0);
      if (sum !== tokens) wrong(`${at}: ${sum} tokens in place of ${tokens}`);
      if ([...after.values()].some(x => x.n < 0 && x.kind !== 0)) wrong(`${at}: less than no tokens`);
      if (p.unexplained) wrong(`${at}: ${p.unexplained} tokens moved and nobody knows how`);
      for (const [k1, a, b, k2, x, y, n, turn] of p.moves) {
        for (const [key, by] of [[`${k1} ${a} ${b}`, -n], [`${k2} ${x} ${y}`, n]]) before.set(key, { n: (before.get(key)?.n || 0) + by });
        if (turn >= p.turns || n < 1) wrong(`${at}: a move has no turn of its own or no tokens`);
      }
      for (const key of new Set([...before.keys(), ...after.keys()])) if ((before.get(key)?.n || 0) !== (after.get(key)?.n || 0)) { wrong(`${at}: the moves do not lead to this picture (${key})`); break; }
      // Links that come and go were told, and so were births.
      const old = new Set(was.links.map(l => pair(l[0], l[1]))), fresh = new Set(p.links.map(l => pair(l[0], l[1]))), made = new Set(p.linked.map(l => pair(l[0], l[1]))), cut = new Set(p.cut.map(l => pair(l[0], l[1])));
      if ([...fresh].some(k => !old.has(k) && !made.has(k)) || [...old].some(k => !fresh.has(k) && !cut.has(k))) wrong(`${at}: a link came or went and nobody told`);
      const there = new Set(was.agents.map(a => a[0])), born = new Set(p.born.map(b => b[0]));
      if (p.agents.some(a => !there.has(a[0]) && !born.has(a[0]))) wrong(`${at}: somebody came from nowhere`);
      if (!l.scenes[p.scene]?.says || !l.scenes[p.scene].title) wrong(`${at}: this part has no words`);
      const said = happened(was, p, l.told.contest.is === '1');
      if (typeof said !== 'string' || /NaN|undefined/.test(said)) wrong(`${at}: it says “${said}”`);
      if ((p.moves.length || fresh.size !== old.size || p.minds.length || p.won.length || p.walks.length) && !said) wrong(`${at}: something happens and nobody says it`);
      if (said) scenes.add(p.scene);
      was = p;
      pictures++;
    }
    // Every phase of this step, in its order.
    const due = l.parts.filter(p => p.phase && s.step % p.every === p.first).map(p => p.beat), seen = s.pictures.map(p => p.beat).filter((b, i, all) => b < 30 && b !== all[i - 1]);
    if (due.join() !== seen.join()) wrong(`${where}: it should show the phases ${due}, not ${seen}`);
    steps++;
  }

  // ---- the words
  const order = [...l.told.order.is.matchAll(/([a-z])(\d*)/g)], named = new Set(['order', ...besides(table, l.told).flatMap(g => g.names)]);
  if (l.parts.filter(p => p.phase).map(p => p.phase).join('') !== order.map(m => m[1]).join('')) wrong(`${number}: its parts are not those of its number`);
  for (const p of l.parts) {
    const { on, off } = answers(table, l.told, p.rules);
    if (!on.length && !off.length) { if (p.phase !== 'm') wrong(`${number}: “${p.title}” has no words`); }
    for (const r of [...on, ...off]) { named.add(r.name); if (!r.ask || !r.answer) wrong(`${number}: ${r.name} is not told`); }
    if (!p.title) wrong(`${number}: a part without a title`);
    phases.add(p.phase || (p.beat === 30 ? 'begin' : 'end'));
  }
  for (const s of table.settings) if (!l.told[s.name].idle && !named.has(s.name)) wrong(`${number}: nobody tells the rule ${s.name}`);
  // A part tells only rules that its phase tells too, so that they stand out in the list.
  for (const p of film.flatMap(s => s.pictures)) { const part = l.parts.find(x => x.beat === p.beat); if (!part) wrong(`${number}: a picture belongs to no part`); else for (const r of l.scenes[p.scene].rules) if (p.scene !== 'deal' && !part.rules.includes(r)) wrong(`${p.scene} names ${r}, and “${part.title}” does not`); }

  // ---- the program
  const text = one.text(number), all = pieces(text), same = say('program', number);
  if (text.trimEnd() !== same) wrong(`${number}: the laptop writes another program`);
  if (all.map(p => p.text).join('\n') !== text.replace(/\n$/, '') && all.map(p => p.text).join('\n') !== text) wrong(`${number}: the pieces are not the program`);
  if (code(text) !== +say('lines', number)) wrong(`${number}: ${code(text)} lines of code, and the engine counts ${say('lines', number)}`);
  for (const p of l.parts) {
    const own = belongs(all, p.beat), called = new RegExp(`play\\(${p.beat}, (\\w+)\\)`).exec(text);
    if (called && ![...own].some(x => x.names.includes(called[1]))) wrong(`${number}: the part for “${p.title}” is not found in the program`);
  }

  // ---- the small copy of a large world
  if (k % 4 === 0) {
    const large = one.learn(start), film = one.film(large.small, 24);
    if (one.fit(large.small).address !== large.small) wrong(`${start}: its small copy has two numbers`);
    if (film.some(s => s.pictures.some(p => p.agents.length > 130))) wrong(`${large.small}: too large to follow`);
    if (large.told.order.is !== large.less.order.is) wrong(`${start}: the small copy has another order`);
    copies++;
  }
}
for (const p of [...table.phases.map(p => p.letter), 'begin', 'end']) if (!phases.has(p)) wrong(`no world had the part ${p}`);
const missing = Object.keys(one.learn('start').scenes).filter(s => s !== 'nothing' && !scenes.has(s));
if (missing.length) wrong(`never seen: ${missing}`);
if (bad.size) { console.error([...bad].slice(0, 30).join('\n') + `\n${bad.size} in all`); process.exit(1); }
console.log(`${WORLDS} worlds, ${steps} steps, ${pictures} pictures: the last one of each step is the world itself, all ${scenes.size} kinds of parts were seen, no token is lost, and every phase has its words. ${copies} small copies. ${((performance.now() - from) / 1000).toFixed(0)} seconds`);
