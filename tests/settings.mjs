// One list of settings for all worlds: the page names those the engine has, every choice in a menu makes a world from very different starts,
// and the browser plays it like the laptop.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
globalThis.addEventListener ||= () => {};
const { SETTINGS, changed } = await import('../site/js/settings.js');
const root = new URL('..', import.meta.url).pathname, gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const { instance } = await WebAssembly.instantiate(readFileSync(process.env.WASM || `${root}site/gol2.wasm`), {});
const gol = instance.exports, words = n => Buffer.from(gol.memory.buffer, gol.text_at(), n).toString();
const fail = why => { console.error(why); process.exit(1); };
const say = (...list) => execFileSync(gol2, list, { stdio: ['ignore', 'pipe', 'ignore'] }).toString().trim();
const bad = [], wrong = why => bad.push(why);
const open = (address, tries) => {
  const given = Buffer.from(address);
  new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(given);
  const n = gol.open(given.length, false);
  if (n < 0) { const why = `${address} does not open: ${words(-n)}`; if (tries) throw Error(why); fail(why); }
  return { address: words(n), is: JSON.parse(words(gol.settings())).is };
};

const known = ['first-settings', 'our-settings'].flatMap(c => say(c).split('\n').map(JSON.parse)).filter(s => s.name !== 'seed');
const apart = (a, b) => a.filter(x => !b.includes(x)).join(' ');
const names = known.map(s => s.name), here = [...SETTINGS.keys()];
if (apart(names, here) + apart(here, names)) fail(`only the engine has ${apart(names, here)}, only the page has ${apart(here, names)}`);
for (const { name, values } of known) {
  const mine = SETTINGS.get(name)[2].map(v => v[0]);
  if (values.length && values.slice().sort().join() !== mine.slice().sort().join()) fail(`${name} has the values ${values}, and the page has ${mine}`);
}

// A trial or a rule beside one goes only with some worlds, and rules that can grow do not divide tokens in shares. There the engine says why not.
const PICKY = new Set(['trial', 'strangers_meet', 'crumbs']), small = 'total_tokens=1000,seed=1';
const ours = new Set(say('our-settings').split('\n').map(l => JSON.parse(l).name));
let choices = 0, refused = 0, empty = 0;
for (const start of ['B1;n_nodes=40,hidden_layers=8,message_amount=2', 'B2;hidden_layers=8', '321213222-g0-m3-u4', '400010260-g0-m4-u4-y6', '100013020-g8-m4-u4', '321213222;contested=shares,links=lapse', 'B2;minds=4', 'B2;contested=food,deaths=largest_piece']) {
  const from = open(`${start}${start.includes(';') ? ',' : ';'}${small}`);
  for (const [name, , values] of SETTINGS.values()) {
    if (name === 'total_tokens' && !from.is[name][1]) wrong('a world without a menu for its tokens');
    if (!from.is[name][1]) continue;
    for (const [v] of values) {
      if (['total_tokens', 'n_nodes', 'founders'].includes(name) && +v > 1000) continue;
      const wish = changed(from.address, from.is, name, v);
      if (PICKY.has(name) || name === 'minds' && v === '7' && from.is.contested[0] === 'shares') { try { say('name', wish); } catch { refused++; continue; } }
      let now;
      try { now = open(wish, true); } catch (e) { wrong(e.message); continue; }
      // Our laws leave out what has no meaning beside the other rules, and the page says so. The settings of the first project hold as they are.
      if (now.is[name][0] !== v && now.is[name][1]) { if (ours.has(name)) empty++; else wrong(`${wish} gives ${now.address}, where ${name} is ${now.is[name][0]}`); }
      if (open(now.address).address !== now.address) wrong(`${now.address} has a second name`);
      gol.step(2);
      choices++;
    }
  }
}
if (bad.length) fail(bad.join('\n'));

let same = 0;
for (const address of ['B1,total_tokens=2000,n_nodes=40', 'B2,total_tokens=4000', 'B2,total_tokens=3000,link_search=walk,redistribution=local,mix_at_birth=on', 'B1,total_tokens=2000,brain_kind=binary,hidden_layers=16', 'B1,total_tokens=2000,hidden_layers=16,islands=on,islands_births=always,islands_tokens=island',
  'B2,contested=food,total_tokens=3000', 'B2,minds=4,passes=both,total_tokens=3000', '321213222,contested=shares,deaths=estate,mend_on_death=on,total_tokens=3000', '100013020-g8,minds=brain,hidden_layers=8,message_amount=2,total_tokens=1000']) {
  const { address: name } = open(`${address},seed=7`);
  gol.step(40);
  const a = words(gol.fingerprint()), b = say('state', name, String(gol.now()));
  if (a !== b) fail(`${name} differs after step ${gol.now()}: ${a} in the browser, ${b} on the laptop`);
  same++;
}
console.log(`${names.length} settings, ${choices} choices all make a world (${empty} mean nothing beside the other rules, ${refused} are refused with a reason), and ${same} worlds are the same in the browser and on the laptop`);
