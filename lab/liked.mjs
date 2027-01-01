// Worlds of the old engine by chance, drawn by the same code as its button "Random world", with the same limits to begin with (no large brains).
// The marked worlds in interesting.json were found with that button. So these are what the author could have met instead.
//     node lab/liked.mjs TOKENS HOW_MANY LUCK     one number for each line
import { readFileSync } from 'node:fs';
globalThis.addEventListener ||= () => {};
const { ROWS } = await import('../site/js/settings.js');
const { draw, START } = await import('../site/js/draw.js');
const { instance } = await WebAssembly.instantiate(readFileSync(new URL('../site/gol2.wasm', import.meta.url)), {});
const gol = instance.exports, [tokens, many, seed] = process.argv.slice(2);
const fit = text => {
  const given = Buffer.from(text);
  new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(given);
  const n = gol.fit(given.length);
  if (n < 0) return null;
  const { address, told } = JSON.parse(Buffer.from(gol.memory.buffer, gol.text_at(), n).toString());
  return { address, is: told.is };
};
let state = +seed;
const luck = () => { state = state + 0x6D2B79F5 | 0; let t = Math.imul(state ^ state >>> 15, 1 | state); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const sizes = ROWS.find(r => r.id === 'total_tokens').options.map(o => o.key);
if (!sizes.includes(tokens)) throw new Error(`no such size: ${tokens}`);
const limits = { ...START, total_tokens: { not: sizes.filter(k => k !== tokens) } };
for (let k = 0; k < +many;) { const { address } = draw(fit, limits, luck); if (address) { console.log(address); k++; } }
