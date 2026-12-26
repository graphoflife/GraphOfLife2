// The page Space plays the same rule as the lab (tree T): with the same luck, every link and every token is at the same place.
//   node tests/matter.mjs [python with numpy]
import { Space, Matter } from '../site/js/matter.js';
import { execFileSync } from 'node:child_process';
const root = new URL('../', import.meta.url).pathname, python = process.argv[2] ?? 'python3';
const worlds = [[120, 10, 0.5, 0.12, 1], [200, 12, 0.5, 0, 2], [300, 20, 0.25, 0.06, 3]], rounds = 40, alive = 0.03, heats = [0.6, 0.3, 0.14];

// The lab's program with the luck of the page: the same numbers from the same seed, and places looked at in order.
const lab = `
import sys, json, hashlib
sys.path.insert(0, 'lab')
import tissue, matter
class Luck:
    def __init__(self, seed): self.a = seed & 0xFFFFFFFF
    def random(self):
        many = lambda a, b: a * b & 0xFFFFFFFF
        self.a = t = self.a + 0x6D2B79F5 & 0xFFFFFFFF
        t = many(t ^ t >> 15, t | 1)
        t ^= t + many(t ^ t >> 7, t | 61) & 0xFFFFFFFF
        return (t ^ t >> 14) / 4294967296
    def randrange(self, n): return int(self.random() * n)
    def choice(self, v): return v[self.randrange(len(v))]
    def shuffle(self, v):
        for i in range(len(v) - 1, 0, -1):
            j = self.randrange(i + 1)
            v[i], v[j] = v[j], v[i]
class shim: Random = Luck
tissue.random = matter.random = shim
matter.World.order = staticmethod(sorted)
for agents, each, pull, push, seed in json.loads(sys.argv[1]):
    w, debt = matter.World('4 pairs', agents, each / agents + 1e-9, seed, pull, 'strict', push), 0
    for heat in ${JSON.stringify(heats)}:
        for _ in range(${rounds}):
            for _ in w.at: w.step(heat)
            debt += ${alive} * agents
            while debt >= 1:
                w.turn()
                debt -= 1
        print(json.dumps([sorted([i, *sorted(v)] for i, v in w.near.items()), w.at, w.free, w.lumps()], separators=(',', ':')))
`;
const theirs = execFileSync(python, ['-c', lab, JSON.stringify(worlds)], { cwd: root, maxBuffer: 1e8 }).toString().trim().split('\n');
let wrong = 0, at = 0;
const say = t => { console.log(t); wrong++; };
for (const [agents, each, pull, push, seed] of worlds) {
  const space = new Space(agents, seed);
  space.quick = false;
  while (space.all.length < agents) space.grow();
  const m = new Matter(space, { each, pull, push, seed }), links = () => [...space.near.values()].reduce((n, v) => n + v.size, 0) / 2, paid = links();
  let debt = 0;
  for (const heat of heats) {
    for (let r = 0; r < rounds; r++) {
      for (let k = 0; k < m.at.length; k++) m.step(heat);
      for (debt += alive * agents; debt >= 1; debt--) m.turn();
    }
    const ours = JSON.stringify([[...space.near.keys()].sort((a, b) => a - b).map(i => [i, ...space.list(i)]), m.at, space.free, m.lumps().sizes]);
    if (ours !== theirs[at++]) say(`${agents} agents, seed ${seed}, heat ${heat}: the page and the lab do not agree`);
    if (links() + space.free.length !== paid) say(`${agents} agents: links and free tokens are ${links()} + ${space.free.length}, not ${paid}`);
    if (!space.all.every(i => space.clean(i))) say(`${agents} agents: somebody stands outside a clean space`);
    if (m.at.some((i, k) => m.has.get(i)[m.colour[k]] !== k)) say(`${agents} agents: a token is lost`);
  }
}
// The page itself leaves out who could not pay. That must not change what the space becomes: the same links, all paid for, and everybody in a clean space.
const usual = quick => {
  const space = new Space(300, 9), links = () => [...space.near.values()].reduce((n, v) => n + v.size, 0) / 2, seen = [];
  space.quick = quick;
  while (space.all.length < 300) space.grow();
  const paid = links();
  for (let k = 0; k < 1500; k++) { space.turn(); if (k >= 300 && k % 10 === 0) seen.push(links() / space.all.length); }
  if (links() + space.free.length !== paid || !space.all.every(i => space.clean(i))) say(`quick ${quick}: links are not paid for, or the space is not clean`);
  return seen.reduce((a, b) => a + b) / seen.length;
};
const [all, some] = [usual(false), usual(true)];
if (Math.abs(all - some) > 0.05) say(`links for each agent: ${all.toFixed(3)} if all are asked, ${some.toFixed(3)} if not`);
console.log(wrong ? `${wrong} things are wrong with matter` : `${worlds.length} spaces with matter are the same on the page and in the lab`);
process.exit(wrong ? 1 : 0);
