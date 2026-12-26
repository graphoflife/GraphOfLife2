// Every setting of the first Graph of Life: the page names those the engine has, every choice in a menu makes a world, and the browser plays it like the laptop.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
globalThis.addEventListener ||= () => {};
const { SETTINGS, HAVE, changed, parseFirst, textFirst } = await import('../site/js/first.js');
const root = new URL('..', import.meta.url).pathname, gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const { instance } = await WebAssembly.instantiate(readFileSync(process.env.WASM || `${root}site/gol2.wasm`), {});
const gol = instance.exports, words = n => Buffer.from(gol.memory.buffer, gol.text_at(), n).toString();
const fail = why => { console.error(why); process.exit(1); };
const open = address => {
  const given = Buffer.from(address);
  new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(given);
  const n = gol.open(given.length, false);
  if (n < 0) fail(`${address} does not open: ${words(-n)}`);
  return words(n);
};

const known = execFileSync(gol2, ['first-settings']).toString().trim().split('\n').map(JSON.parse).filter(s => s.name !== 'seed');
if (known.map(s => s.name).sort().join() !== [...SETTINGS.keys()].sort().join()) fail(`the page has other settings than the engine: ${known.map(s => s.name).filter(n => !SETTINGS.has(n))} ${[...SETTINGS.keys()].filter(n => !known.some(s => s.name === n))}`);
for (const { name, values, is } of known) {
  const mine = SETTINGS.get(name)[2].map(v => v[0]);
  if (values.length && values.slice().sort().join() !== mine.slice().sort().join()) fail(`${name} has the values ${values}, and the page has ${mine}`);
  ['gol-1', 'B1', 'B2'].forEach((base, k) => { const has = HAVE[base][name]; if (has !== is[k] && !(has === '0' && ['n_nodes', 'k_neighbors'].includes(name))) fail(`${base} has ${name}=${is[k]}, and the page says ${has}`); });
}

let choices = 0;
for (const base of ['B1', 'B2']) for (const [name, , values] of SETTINGS.values()) for (const [v] of values) {
  const small = ['total_tokens', 'n_nodes'].includes(name) ? {} : { total_tokens: '1000', n_nodes: '40' };
  const a = changed(parseFirst(`${base},message_amount=2,hidden_layers=8,total_tokens=5000`), name, v);
  Object.assign(a.is, small);
  open(textFirst(a));
  gol.step(1);
  choices++;
}

let same = 0;
for (const address of ['B1,total_tokens=2000,n_nodes=40', 'B2,total_tokens=4000', 'B2,total_tokens=3000,link_search=walk,redistribution=local,mix_at_birth=on', 'B1,total_tokens=2000,brain_kind=binary,hidden_layers=16', 'B1,total_tokens=2000,hidden_layers=16,islands=on,islands_births=always,islands_tokens=island']) {
  open(`${address},seed=7`);
  gol.step(40);
  const here = words(gol.fingerprint()), there = execFileSync(gol2, ['first-state', `${address},seed=7`, String(gol.now())]).toString().trim();
  if (here !== there) fail(`${address} differs after step ${gol.now()}: ${here} in the browser, ${there} on the laptop`);
  same++;
}
console.log(`${known.length} settings, ${choices} choices all make a world, and ${same} worlds are the same in the browser and on the laptop`);
