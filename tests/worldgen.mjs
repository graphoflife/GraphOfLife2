// The page 3DWorldGen: the browser and the laptop must grow the same graphs to the last digit, and the page must know every setting.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const root = new URL('..', import.meta.url).pathname, gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const { instance } = await WebAssembly.instantiate(readFileSync(`${root}site/gol2.wasm`), {}), gol = instance.exports;
const words = n => Buffer.from(gol.memory.buffer, gol.text_at(), Math.abs(n)).toString();
const send = text => { const b = Buffer.from(text); new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(b); return b.length; };
const lab = (args, input) => execFileSync(gol2, args, { input, maxBuffer: 1e9 }).toString().trim();
const must = (ok, why) => { if (!ok) { console.error(why); process.exit(1); } };

// One table for both.
const table = JSON.parse(words(gol.grow_table()));
must(JSON.stringify(JSON.parse(lab(['grow-settings']))) === JSON.stringify(table), 'the tables differ');
const groups = [...new Set(table.map(s => s.group))];
must(groups.join() === 'Points,Links,Afterwards,Size', `the page has columns for other groups than ${groups}`);
for (const s of table) must(s.label && s.about && s.words.every(w => w.length === 3 && w.every(Boolean)), `${s.name} is not explained`);

// Numbers go around: by chance, in words, and with one wish after the other.
const numbers = ['GP0-K0-N4096-S1'];
for (let k = 0; k < 400; k++) {
  const n = gol.grow_any(send(`GN${[200, 900, 3000][k % 3]}`), k);
  must(n > 0, words(n));
  const number = words(n), again = gol.grow_fit(send(number)), fit = JSON.parse(words(again));
  must(fit.address === number, `${number} became ${fit.address}`);
  must(Object.keys(fit.told).join() === table.map(s => s.name).join(), 'a setting is missing');
  const said = Object.entries(fit.told).map(([name, v]) => `${name}=${v[0]}`).join(',');
  must(gol.grow_fit(send(said)) > 0 && JSON.parse(words(gol.grow_fit(send(said)))).address === number, `${said} is not ${number}`);
  numbers.push(number);
}
for (const s of table) for (const v of s.words.length ? s.words.map(w => w[0]) : s.name === 'number' ? [8, 5000] : s.range.slice(0, 2)) {
  for (const number of numbers.slice(0, 60)) must(gol.grow_fit(send(`${number};${s.name}=${v}`)) > 0, `${number} does not take ${s.name}=${v}: ${words(gol.grow_fit(send(`${number};${s.name}=${v}`)))}`);
}
must(gol.grow_fit(send('GP99')) < 0 && gol.grow_open(send('C3D2')) < 0, 'nonsense is taken for a graph');

// Every digit of the facts, and one number for all places and links.
numbers.push('GP5-K4f2-N60000-S3', 'GP6o6d0.9-K1v2-M5-C10w1-W1-N30000d0.3-S9', 'GP7-K3b1-E2-N20000-S4', 'GP3j0.5-K4f1c0.3-H5-N20000-S2');
const there = lab(['grow-many'], numbers.join('\n')).split('\n');
numbers.forEach((number, k) => {
  const n = gol.grow_open(send(number));
  must(n > 0, `${number}: ${words(n)}`);
  const text = words(n), here = text.slice(text.indexOf(',"grown":') + 9, -1);
  must(here === there[k], `${number} differs:\n${here}\n${there[k]}`);
  const facts = JSON.parse(here).facts, many = gol.grow_draw();
  must(many === facts.nodes && gol.links_count() === facts.links, `${number}: the drawing has ${many} points and ${gol.links_count()} links`);
  if (k % 20 === 0) must(gol.grow_crowds() === many && [0, 40 * 40].includes(gol.grow_slice(0.3, 40)), `${number}: no picture of the densities`);
});
console.log(`${numbers.length} grown graphs are the same in the browser and on the laptop, and ${table.length} settings are explained`);
