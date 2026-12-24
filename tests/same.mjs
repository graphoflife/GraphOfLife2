// The browser and the laptop must play the same world, to the last token.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const root = new URL('..', import.meta.url).pathname;
const gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const { instance } = await WebAssembly.instantiate(readFileSync(`${root}site/gol2.wasm`), {});
const gol = instance.exports, words = n => Buffer.from(gol.memory.buffer, gol.text_at(), n).toString();
const laws = execFileSync(gol2, ['laws'], { maxBuffer: 1e8 }).toString().trim().split('\n');
// Laws in which food runs downhill come last in the list, so every sixth world has one.
const flows = laws.filter(l => l[0] === '4');
let same = 0;
for (let k = 0; k < 60; k++) {
  const from = k % 6 === 4 ? flows : laws;
  const address = `${from[(k * 7919 + 13) % from.length]}-g${k % 51}-m${k % 8}-u3-t${[600, 2000, 5000][k % 3]}-s${k}${k % 6 === 5 ? `-r${(k * 5 + 1) % 7}` : ''}${k % 12 === 4 ? `-w${4 + k % 5}` : ''}${k % 18 === 4 ? '-y4' : ''}${['', '-a5', '-e3-v1', '-b1-l6', '-i2', '-a6-c5-h1', '-b2-v1'][k % 7]}`;
  const given = Buffer.from(address);
  new Uint8Array(gol.memory.buffer, gol.inbox(), 256).set(given);
  if (gol.open(given.length, false) < 0) throw new Error(`${address} does not open`);
  // The page stops at two agents or fewer steps; a plain step count is compared here.
  gol.step(100);
  const here = words(gol.fingerprint()), there = execFileSync(gol2, ['state', address, String(gol.now())]).toString().trim();
  if (here !== there) throw new Error(`${address} differs: ${here} in the browser, ${there} on the laptop`);
  same++;
}
console.log(`${same} worlds are the same in the browser and on the laptop`);
