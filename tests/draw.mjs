// The button "Random world". Whatever answer of whatever menu is asked for, a world is drawn that has it. What is excluded never comes.
// What cannot be is said, and does not hang. And reading a world without building it says the same as opening it.
import { readFileSync } from 'node:fs';
globalThis.addEventListener ||= () => {};
const { ROWS, locked, chosen } = await import('../site/js/settings.js');
const { draw, said, keeps, START } = await import('../site/js/draw.js');
const root = new URL('..', import.meta.url).pathname;
const { instance } = await WebAssembly.instantiate(readFileSync(`${root}site/gol2.wasm`), {});
const gol = instance.exports, words = n => Buffer.from(gol.memory.buffer, gol.text_at(), n).toString();
const put = text => { const given = Buffer.from(text); new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(given); return given.length; };
const fit = text => { const n = gol.fit(put(text)); if (n < 0) return null; const { address, told } = JSON.parse(words(n)); return { address, is: told.is }; };
const bad = [], wrong = why => bad.push(why);
let state = 11;
const luck = () => { state = state + 0x6D2B79F5 | 0; let t = Math.imul(state ^ state >>> 15, 1 | state); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const pick = list => list[Math.floor(luck() * list.length)];

/** Every world must open under its own number, with the settings it was drawn with. */
function sound(world, limits, what) {
  if (world.failed) { wrong(`${what}: no world, for ${world.failed}`); return; }
  if (+world.is.total_tokens[0] <= 5000 && !/-/.test(world.is.hidden_layers[0])) {
    const n = gol.open(put(world.address), false);
    if (n < 0) wrong(`${what}: ${world.address} does not open: ${words(-n)}`);
    else if (words(n) !== world.address) wrong(`${what}: ${world.address} has another number`);
    else if (JSON.stringify(JSON.parse(words(gol.settings())).is) !== JSON.stringify(world.is)) wrong(`${what}: ${world.address} was read otherwise than it opens`);
  }
  for (const r of ROWS) if (!keeps(limits, r, world.is)) wrong(`${what}: ${world.address} has ${chosen(r, world.is)?.text} for ${r.id}`);
}

let asked = 0, free = 0, slowest = 0;
const timed = limits => { const from = performance.now(), world = draw(fit, limits, luck); slowest = Math.max(slowest, performance.now() - from); return world; };
for (const row of ROWS) for (const one of said(row)) {
  const limits = { [row.id]: { not: row.options.filter(o => !one.keys.includes(o.key)).map(o => o.key), must: true } }, world = timed(limits);
  sound(world, limits, `only “${one.text}” for ${row.id}`);
  if (!world.failed && (locked(row, world.is) || chosen(row, world.is).text !== one.text)) wrong(`${world.address} should have “${one.text}” for ${row.id}`);
  asked++;
}
// Many limits at once: some answers of every third menu are excluded.
for (let k = 0; k < 150; k++) {
  const limits = {};
  for (const row of ROWS) if (luck() < 1 / 3) { const all = said(row), stay = pick(all); limits[row.id] = { not: all.filter(a => a !== stay && luck() < 0.4).flatMap(a => a.keys) }; }
  // Only births, but with a contest or with births of another kind: there is no such world.
  const left = id => ROWS.find(r => r.id === id).options.map(o => o.key).filter(k => !limits[id]?.not.includes(k));
  if (left('round').join() === 'births_only' && !(left('contested').includes('nothing') && left('births').includes('shares') && left('links').includes('lapse') && left('deaths').includes('estate'))) continue;
  // Births of one kind, but only links that a child gets with births of the other kind: there is none either.
  const kinds = ['C3D2F1P2-B1H3-X2-L2K2-M3', 'B2'].filter((_, large) => left('births').some(b => (b === 'shares') === !!large)).map(a => fit(a).is);
  if (!kinds.some(is => ROWS.find(r => r.id === 'links_of_child').options.some(o => left('links_of_child').includes(o.key) && (!o.when || o.when(is))))) continue;
  sound(timed(limits), limits, `draw ${k}`);
  free++;
}
for (let k = 0; k < 50; k++) sound(timed(START), START, 'the limits to begin with');
// Two answers that cannot be together.
const force = (id, text) => { const row = ROWS.find(r => r.id === id); return { [id]: { not: row.options.filter(o => o.text !== text).map(o => o.key), must: true } }; };
const never = { ...force('contested', ROWS.find(r => r.id === 'contested').options.find(o => o.key === 'food').text), ...force('islands', 'yes') };
if (!timed(never).failed?.length) wrong('islands where food runs downhill should not be possible');
if (slowest > 4000) wrong(`one draw took ${Math.round(slowest)} ms`);
if (bad.length) { console.error(bad.slice(0, 40).join('\n') + `\n${bad.length} in all, slowest ${Math.round(slowest)} ms`); process.exit(1); }
console.log(`each of ${asked} answers can be asked for, ${free} worlds keep to many limits at once, and the slowest draw took ${Math.round(slowest)} ms`);
