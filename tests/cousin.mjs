// The search for the cousin of a network: the browser must go the same way as the laptop, to the last digit.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const root = new URL('..', import.meta.url).pathname, gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const { instance } = await WebAssembly.instantiate(readFileSync(`${root}site/gol2.wasm`), {}), gol = instance.exports;
const words = n => Buffer.from(gol.memory.buffer, gol.text_at(), Math.abs(n)).toString();
const send = text => { const b = Buffer.from(text); new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(b); return b.length; };
const must = (ok, why) => { if (!ok) { console.error(why); process.exit(1); } };

// Node names as the laptop gives them: in the order in which they are read.
function named(text) {
  const names = new Map(), ends = text.trim().split(/\s+/).map(x => { if (!names.has(x)) names.set(x, names.size); return names.get(x); });
  return { nodes: names.size, ends };
}
let rounds = 0;
for (const [what, many, start] of [
  [['links', 'C3D1F3P3-B0H4-X3-L4K0-M3-Rf32-T4096-S1', '512'], 150, ''],
  [['grow', 'GP6-K4f2m5-W1-N1200-S9', 'links'], 100, 'GP0-K4f2m5-W1-N100-S1'],
  [['grow', 'GP5s2-K0m4-C10-W1-N14000-S9', 'links'], 40, ''],
]) {
  const links = execFileSync(gol2, what, { maxBuffer: 1e9 }).toString(), { nodes, ends } = named(links);
  const at = gol.cousin_links(ends.length / 2);
  new Uint32Array(gol.memory.buffer, at, ends.length).set(ends);
  const opened = gol.cousin_open(0, nodes, 7, start ? send(start) : 0);
  must(opened > 0, words(opened));
  let last = Infinity, here = '';
  for (let k = 0; k < many; k++) {
    here = words(gol.cousin_round());
    const said = JSON.parse(here), now = said.best ? said.distance : Infinity;
    must(said.round === k + 1 && now <= last, `round ${k + 1}: ${now} after ${last}`);
    last = now;
  }
  const lines = execFileSync(gol2, ['cousin', String(many), '7', ...(start ? [start] : [])], { input: links, maxBuffer: 1e9 }).toString().trim().split('\n');
  const there = JSON.parse(lines.at(-1));
  delete there.seconds;
  must(JSON.stringify(there) === JSON.stringify(JSON.parse(here)), `${what.join(' ')} differs:\n${here}\n${lines.at(-1)}`);
  must(gol.grow_open(send(there.best)) > 0, `${there.best} does not grow`);
  rounds += many;
}

// The open graph and the open world can be asked for, and mistakes are told.
must(gol.cousin_open(2, 0, 1, 0) > 0, 'the open graph has no search');
for (let k = 0; k < 6; k++) must(gol.cousin_round() > 0, 'a round fails');
must(JSON.parse(words(gol.cousin_round())).best, 'nothing is found after seven rounds');
must(gol.open(send('C3D2F1P2-B1H3-X2-L2K2-M3-T1024-S1'), false) > 0, 'no world');
gol.step(100);
must(gol.cousin_open(1, 0, 1, 0) > 0, 'the open world has no search');
gol.cousin_links(1);
must(gol.cousin_open(0, 1, 1, 0) < 0 && gol.cousin_round() < 0, 'a single node has a cousin');
gol.cousin_close();
console.log(`${rounds} rounds of three searches are the same in the browser and on the laptop`);
