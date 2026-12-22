// Counts loops the slow way in small networks made by chance, and compares.
import { loops } from '../site/js/loops.js';

let luck = 1;
const chance = n => { luck = (luck * 1103515245 + 12345) % 2147483648; return Math.floor(luck / 2147483648 * n); };
let compared = 0;
for (let round = 0; round < 400; round++) {
  const n = 2 + chance(12), have = new Set(), links = [];
  for (let k = chance(26); k--;) { const a = chance(n), b = chance(n), key = `${Math.min(a, b)} ${Math.max(a, b)}`; if (a !== b && !have.has(key)) { have.add(key); links.push(a, b); } }
  const linked = (a, b) => have.has(`${Math.min(a, b)} ${Math.max(a, b)}`), all = [...Array(n).keys()];
  const got = loops(n, Uint32Array.from(links));
  for (let k = 0; k < links.length / 2; k++) {
    const a = links[2 * k], b = links[2 * k + 1];
    let want = 0;
    for (const c of all) { if (linked(a, c) && linked(c, b)) want++; for (const d of all) if (c !== b && d !== a && c !== d && linked(a, c) && linked(c, d) && linked(d, b)) want++; }
    const reached = new Set([a]);
    for (const x of reached) for (const y of all) if (linked(x, y) && !(x === a && y === b) && !(x === b && y === a)) reached.add(y);
    if (!reached.has(b)) want = -1;
    if (got[k] !== want) { console.error(`round ${round}: link ${a}-${b} counts ${got[k]}, not ${want}, in ${links}`); process.exit(1); }
    compared++;
  }
}
console.log(`${compared} links counted twice, the same each time`);
