// One list of settings for all worlds. The menus name all those the engine has and can give each every value. A menu is locked where its
// settings change nothing: that is compared with the engine by playing. Every answer that is not barred makes a world, from very different
// starts, and the browser plays it like the laptop.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
globalThis.addEventListener ||= () => {};
const { ROWS, LOCKS, changed, chosen, locked, answers } = await import('../site/js/settings.js');
const root = new URL('..', import.meta.url).pathname, gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const { instance } = await WebAssembly.instantiate(readFileSync(process.env.WASM || `${root}site/gol2.wasm`), {});
const gol = instance.exports, words = n => Buffer.from(gol.memory.buffer, gol.text_at(), n).toString();
const fail = why => { console.error(why); process.exit(1); };
const say = (...list) => execFileSync(gol2, list, { stdio: ['ignore', 'pipe', 'ignore'] }).toString().trim();
const bad = new Set(), wrong = why => bad.add(why);
const open = address => {
  const given = Buffer.from(address);
  new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(given);
  const n = gol.open(given.length, false);
  if (n < 0) throw Error(`${address} does not open: ${words(-n)}`);
  return { address: words(n), is: JSON.parse(words(gol.settings())).is };
};
const state = (address, steps) => { open(address); gol.step(steps); return words(gol.fingerprint()); };

const known = say('all-settings').split('\n').map(l => JSON.parse(l)).filter(s => s.name !== 'seed');
const apart = (a, b) => a.filter(x => !b.includes(x)).join(' ');
const names = known.map(s => s.name), all = ROWS.filter(r => !r.needs).flatMap(r => r.names), here = [...new Set(ROWS.flatMap(r => r.names))];
if (apart(names, here) + apart(here, names) || all.length !== names.length) fail(`only the engine has ${apart(names, here)}, only the page has ${apart(here, names)}, or a setting stands in two menus`);
for (const { name, words: values } of known) {
  const mine = [...new Set(ROWS.filter(r => r.names.includes(name)).flatMap(r => r.options).map(o => o.gives[name]).filter(v => v !== undefined))];
  if (values.length && values.slice().sort().join() !== mine.sort().join()) fail(`${name} has the values ${values}, and the page has ${mine}`);
}

// Some settings change the state, but only through other luck: a brain nobody asks and messages nobody writes still take their share of chance,
// a brain that could be asked about more is larger, and a spring without tokens still draws who gets it.
const LUCK = is => new Set([...(is.network[0] === 'fixed' ? ['allow_handover'] : []), ...(is.tokens_created_per_phase[0] === '0' ? ['source'] : []), ...(is.exchange_messages[0] === 'off' ? ['message_amount', 'message_prepass'] : []), ...(is.random_decisions[0] === 'on' ? ['hidden_layers', 'brain_kind', 'message_amount', 'random_input_amount', 'sense_time', 'sense_last_game', 'message_prepass'] : [])]);
const B1 = 'B1;founders=40,hidden_layers=8,message_amount=2', B2 = 'B2;hidden_layers=8,founders=60';
const starts = [B1, B2, 'C3D2F1P2-B1H3-X2-L2K2-M3', 'C4y6F2P0-B1H2-X2-L4K0-M4', 'C1F1P0-B1H3-X0-L2K0-M4', 'C5D2P2-B1H3-X2-L8K2-M2', 'B2;minds=4,founders=60', 'B2;contested=food,deaths=largest_piece,founders=60', 'B2;contested=nothing,round=births_only,prune_after=births,founders=60',
  ...['brain_kind=binary', 'exchange_messages=off', 'random_decisions=on', 'mutation_probability=0', 'max_age=0', 'link_search=walk', 'link_search=reach', 'link_search=explore,link_steering=looking', 'link_upkeep=paid_only', 'prune_after=never', 'prune_after=never,allow_gifting=on', 'prune_after=never,link_cost=held', 'two_parents=any', 'winner=larger', 'winner=lottery', 'pool=family,tag_rate=0.2', 'allocation=weakest_first', 'tokens_created_per_phase=30,source=node', 'round=contest_first', 'births=choice', 'links=cut', 'contested=places'].map(x => `${B2},${x}`),
  ...['islands=on', 'network=fixed,prune_after=never', 'islands=on,mutation_probability=0'].map(x => `${B1},${x}`), 'C2D1F2P3-B2H4-X1-L7K1-M2', 'C4w4e4F2P1-B0H2-X0-L2K0-M3', 'C0P3-B0H3-X0-L1K0-M2', 'C3D2F1P2-B1H3-X2-L2K2;minds=brain,hidden_layers=8', 'C3D2F1P2-B1H3-X2-L2K2-M3-Xt9', 'C3D2F1P2-B1H3-X2-L2K2-M7'];
let choices = 0, shut = 0, inert = 0, stops = 0;
const [part, of] = (process.env.PART || '1/1').split('/').map(Number);
for (const [at, start] of starts.entries()) {
  if (at % of !== part - 1) continue;
  let from;
  try { from = open(`${start}${start.includes(';') ? ',' : ';'}total_tokens=1000,seed=1`); } catch (e) { fail(e.message); }
  const { address, is } = from, base = state(address, 12), luck = LUCK(is);
  const heavy = (k, v) => k === 'founders' && +v > 250 || k === 'total_tokens' && +v > 1000 || k === 'hidden_layers' && v.length > 5;
  // A setting the engine leaves out must be locked, and one that is locked must change nothing.
  for (const name of here) {
    const row = ROWS.find(r => r.names.includes(name)), rule = (LOCKS[name] || []).some(r => locked({ ...row, names: [name], options: row.options.map(o => ({ ...o, when: undefined })) }, is));
    if (!rule) { if (!is[name][1] && !locked(row, is) && !row.options.some(o => o.when) && row.names.every(k => !is[k][1])) wrong(`${address}: ${name} means nothing, but its menu is open`); continue; }
    shut++;
    if (!is[name][1] || luck.has(name)) continue;
    for (const v of new Set(ROWS.filter(r => r.names.includes(name)).flatMap(r => r.options).map(o => o.gives[name]))) {
      if (v === undefined || v === is[name][0] || heavy(name, v)) continue;
      let now;
      try { now = state(`${address},${name}=${v}`, 12); } catch { continue; }
      inert++;
      if (now !== base) wrong(`${address}: ${name} is locked, but ${v} plays another world`);
    }
  }
  for (const row of ROWS) {
    const l = locked(row, is), a = answers(row, is);
    if (l) { if (!l.say || !/^First ./.test(l.how) || /undefined/.test(l.how)) wrong(`${address}: ${row.id} does not say what it needs: ${l.how}`); continue; }
    if (!a.now && !a.other) wrong(`${address}: the menu ${row.id} is empty`);
    for (const o of a.list) {
      if (o.barred) { stops++; continue; }
      if (Object.entries(o.gives).some(([k, v]) => heavy(k, v))) continue;
      let now;
      try { now = open(changed(address, is, o.gives)); } catch (e) { wrong(`${address}: ${row.id} ${o.key}: ${e.message}`); continue; }
      if (chosen(row, now.is)?.key !== o.key) wrong(`${changed(address, is, o.gives)} gives ${now.address}, where ${row.id} is ${chosen(row, now.is)?.key}, not ${o.key}`);
      gol.step(2);
      if (open(now.address).address !== now.address) wrong(`${now.address} has a second name`);
      choices++;
    }
  }
}
if (bad.size) fail([...bad].slice(0, 60).join('\n') + `\n${bad.size} in all`);

let same = 0;
if (part === 1) for (const address of ['B1,total_tokens=2000,founders=40', 'B2,total_tokens=4000', 'B2,total_tokens=3000,link_search=walk,redistribution=local,two_parents=any', 'B1,total_tokens=2000,brain_kind=binary,hidden_layers=16', 'B1,total_tokens=2000,hidden_layers=16,islands=on,islands_births=always,islands_tokens=island',
  'B2,contested=food,total_tokens=3000', 'B2,minds=4,passes=both,total_tokens=3000', 'C3D2F1P2-B1H3-X2-L2K2,contested=shares,deaths=estate,mend_on_death=on,total_tokens=3000', 'C1F1P0-B1H3-X0-L2K0,minds=brain,hidden_layers=8,message_amount=2,total_tokens=1000']) {
  const { address: name } = open(`${address},seed=7`);
  gol.step(40);
  const a = words(gol.fingerprint()), b = say('state', name, String(gol.now()));
  if (a !== b) fail(`${name} differs after step ${gol.now()}: ${a} in the browser, ${b} on the laptop`);
  same++;
}
console.log(`${names.length} settings in ${ROWS.length} menus. ${choices} choices from ${starts.length} worlds all make a world that has them, ${stops} answers are barred. ${shut} settings were locked, and ${inert} other values of them change nothing. ${same} worlds are the same in the browser and on the laptop`);
