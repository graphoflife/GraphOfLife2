// In how many loops is a link? Loops of three and four links are counted.
// A link that is only in longer loops counts 0, and one that is in no loop
// at all counts -1: cut it, and the network falls in two.

/** For n agents and links as pairs: one number for each link. */
export function loops(n, links) {
  const m = links.length / 2, at = new Uint32Array(n + 1), to = new Uint32Array(2 * m), by = new Uint32Array(2 * m), out = new Int32Array(m);
  for (const i of links) at[i + 1]++;
  for (let i = 0; i < n; i++) at[i + 1] += at[i];
  const next = at.slice();
  for (let k = 0; k < m; k++) {
    const a = links[2 * k], b = links[2 * k + 1];
    to[next[a]] = b; by[next[a]++] = k;
    to[next[b]] = a; by[next[b]++] = k;
  }
  // For each agent a: how many ways of two links lead from a to d.
  const ways = new Uint32Array(n);
  for (let a = 0; a < n; a++) {
    for (let x = at[a]; x < at[a + 1]; x++) for (let y = at[to[x]]; y < at[to[x] + 1]; y++) ways[to[y]]++;
    for (let x = at[a]; x < at[a + 1]; x++) {
      const b = to[x];
      if (b < a) continue;
      let count = ways[b]; // three links: a to b by way of a shared neighbour
      for (let y = at[b]; y < at[b + 1]; y++) if (to[y] !== a) count += ways[to[y]] - 1; // four: a to b's neighbour, and not by way of b
      out[by[x]] = count;
    }
    for (let x = at[a]; x < at[a + 1]; x++) for (let y = at[to[x]]; y < at[to[x] + 1]; y++) ways[to[y]] = 0;
  }
  // Links in no loop: walk through the network, and note how far back one can get without the link one came by.
  const seen = new Uint32Array(n), back = new Uint32Array(n), turn = at.slice(), came = new Int32Array(n).fill(-1), path = [];
  let clock = 0;
  for (let s = 0; s < n; s++) {
    if (seen[s]) continue;
    path.push(s); seen[s] = back[s] = ++clock;
    while (path.length) {
      const a = path.at(-1);
      if (turn[a] < at[a + 1]) {
        const x = turn[a]++, b = to[x];
        if (by[x] === came[a]) continue;
        if (seen[b]) back[a] = Math.min(back[a], seen[b]);
        else { came[b] = by[x]; seen[b] = back[b] = ++clock; path.push(b); }
      } else {
        path.pop();
        if (!path.length) continue;
        const up = path.at(-1);
        back[up] = Math.min(back[up], back[a]);
        if (back[a] > seen[up]) out[came[a]] = -1;
      }
    }
  }
  return out;
}
