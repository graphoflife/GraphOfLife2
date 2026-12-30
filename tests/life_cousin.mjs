// The way from a world to its cousin, as the page Cousin goes it: the browser plays the world, takes its network and searches, and must find
// the same as the laptop, to the last digit. Then what the page says about it.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import './page.mjs';
const { engine } = await import('../site/js/life-engine.js');
const { asks } = await import('../site/js/cousin-worker.js');
const { WORDS, MARKS, WHOLE, ends, said, verdict } = await import('../site/js/shape-words.js');
const { EXAMPLES, fall, rulesOf } = await import('../site/js/page-cousin.js');
const root = new URL('..', import.meta.url).pathname, bin = `${root}engine/target/release/`, life = process.env.LIFE || `${bin}life`, gol2 = process.env.GOL2 || `${bin}gol2`;
const run = (program, ...list) => execFileSync(program, list, { maxBuffer: 1e9 }).toString().trim();
const must = (ok, why) => { if (!ok) { console.error(why); process.exit(1); } };
const one = await engine(new Uint8Array(readFileSync(`${root}site/gol2.wasm`))), { gol } = one;
// A clock that never moves on: then every call plays one step or one round.
const page = asks(one, { now: () => 0 }), still = asks(one, { now: (t => () => t++)(0) });
const table = JSON.parse(one.said(gol.grow_table())), names = run(gol2, 'shape-names').split('\n').map(l => JSON.parse(l));
let rounds = 0;

// ---- every number that is compared has a name in simple words, and none has two
const compared = names.filter(n => n.compared !== 'told').map(n => n.name);
must(compared.toSorted().join() === Object.keys(WORDS).toSorted().join(), `names in words: ${compared.filter(n => !WORDS[n])} are missing, ${Object.keys(WORDS).filter(n => !compared.includes(n))} are too many`);
must(new Set(Object.values(WORDS).map(w => w[0])).size === compared.length, 'two numbers have the same name');

// A whole world, one searched by small copies, one in many pieces with lone agents, and one that dies out before its step.
for (const [world, steps, many] of [['grown;tokens=4096', 400, 90], ['chain', 120, 40], ['start;tokens=1024', 150, 90], ['circle;tokens=1024', 200, 60]]) {
  const { address } = page.world(world);
  let is = { step: 0 };
  while (is.step < steps && !is.over) is = still.play([steps, 0]);
  const net = page.net();
  must(net.n === is.agents && net.links.length / 2 === is.links && net.step === is.step, `${world}: the network has ${net.n} agents, and the world ${is.agents}`);
  must(run(life, 'links', world, String(steps)) === Array.from({ length: net.links.length / 2 }, (_, k) => `${net.links[2 * k]} ${net.links[2 * k + 1]}`).join('\n'), `${world}: the links differ`);
  if (net.n < 16) { console.log(`${world}: ${net.n} agents are left, too few`); continue; }

  let { state } = still.seek(net), steps_ = [];
  while (state.round < many) { const now = still.rounds(0); state = now.state; steps_.push(...now.found); }
  const there = run(life, 'cousin', world, String(steps), String(state.round));
  must(JSON.stringify(JSON.parse(there)) === JSON.stringify(state), `${world} differs:\n${JSON.stringify(state)}\n${there}`);
  must(state.best && steps_.length && steps_.at(-1)[1] === state.distance && steps_.every(([r, d], k) => !k || r > steps_[k - 1][0] && d <= steps_[k - 1][1]), `${world}: the diagram does not fall to ${state.distance}: ${steps_.join(' ')}`);
  rounds += state.round;

  // What the page says.
  const all = still.compared(), found = ends(state.parts, all), sum = Object.values(state.parts).reduce((a, b) => a + b, 0);
  must(Math.abs(sum - state.nearest) < 1e-9, `${world}: the parts make ${sum}, and the distance of the picture is ${state.nearest}`);
  must(found.worst.join() === state.worst.map(w => w.name).join(), `${world}: the worst are ${found.worst}, and the engine says ${state.worst.map(w => w.name)}`);
  for (const w of state.worst) if (w.name !== 'spread') must(all.target[w.name] === w.target && all.cousin[w.name] === w.cousin, `${world}: ${w.name} differs`);
  must(!found.best.some(k => found.worst.includes(k)) && found.all.length === compared.length, `${world}: a number fits best and worst`);
  for (const k of found.all) for (const s of [all.target, all.cousin]) must(k === 'spread' ? MARKS.every(m => s[`spread_${m}`] >= 0) : !/NaN|–|undefined/.test(said(k, s)), `${world}: ${k} is ${said(k, s)}`);
  must(WHOLE.every(k => k in all.target) && all.target.nodes === net.n, `${world}: the shape is of another network`);
  must(verdict(state).every(Boolean) && !/NaN|undefined/.test(fall(steps_, state)) && fall(steps_, state).includes('class="fell"'), `${world}: nothing is said`);
  must(one.said(gol.grow_open(send(state.best))), `${state.best} does not grow`);
  const rules = rulesOf(JSON.parse(one.said(gol.grow_fit(send(state.best)))).told, table);
  must(rules.length > 2 && rules.flat().every(Boolean), `${state.best}: the settings are not told: ${rules}`);

  // Every node of both networks gets a place.
  for (const g of [net, { n: gol.grow_draw(), links: new Uint32Array(gol.memory.buffer, gol.links_at(), gol.links_count() * 2).slice() }]) {
    page.lay(g);
    const { places } = page.relax(5);
    must(places.length === 3 * g.n && places.every(Number.isFinite), `${world}: a picture has ${places.length / 3} places for ${g.n} nodes`);
  }
  console.log(`${world} at step ${is.step}: ${net.n} agents, ${all.target.pieces} pieces, ${state.cousin}, ${state.distance.toFixed(3)} after ${state.round} rounds`);
}
function send(text) { const b = Buffer.from(text); new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(b); return b.length; }

// ---- mistakes are told in words, and the examples are worlds
for (const [name] of EXAMPLES) must(page.world(name).address, `${name} is no world`);
for (const ask of [() => page.world('C9'), () => page.seek({ n: 5, links: new Uint32Array([0, 1]) }), () => page.compared()]) {
  let why = null;
  try { ask(); } catch (e) { why = e.message; }
  must(why?.length > 9, `a mistake is not told: ${why}`);
}
must(page.lay({ n: 2, links: new Uint32Array([0, 7]) }).places.length === 0, 'a link that leads nowhere is drawn');
for (const what of ['loops', 'groups']) { const a = page.colour([what, 4, new Uint32Array([0, 1, 1, 2, 0, 2])]); must(a.rings?.link.length === 3 || a.groups?.length === 4, `no colour for ${what}`); }
console.log(`${rounds} rounds for worlds of the new engine are the same in the browser and on the laptop`);
