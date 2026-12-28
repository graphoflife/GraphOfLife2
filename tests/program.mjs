// The sample programs on the page Learn: they run, keep every token, and build worlds of the same size as the engine's.
//   node tests/program.mjs [how many laws] [python]
import { program, parts } from '../site/js/explain.js';
import { plain, answer } from '../site/js/law.js';
import { execFile, execFileSync } from 'node:child_process';
import { promisify } from 'node:util';
const run = promisify(execFile), root = new URL('../', import.meta.url).pathname, gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const many = +(process.argv[2] ?? 60), python = process.argv[3] ?? 'python3', RPS = [[0, 1, -1], [-1, 0, 1], [1, -1, 0]];
const laws = execFileSync(gol2, ['laws'], { maxBuffer: 1e8 }).toString().trim().split('\n');
const jobs = Array.from({ length: many }, (_, k) => ({ law: laws[(k * 7919 + 13) % laws.length], m: k % 7, steps: 25, tokens: 200, agents: 50 }));
// Laws in which food runs downhill come last in the list, so some are added here.
const flows = laws.filter(l => l[1] === '4');
for (let k = 0; k < 14; k++) jobs.push({ ...jobs[0], law: flows[(k * 787 + 5) % flows.length], m: k % 7, more: ['', 'springs=3,veins=on', 'trades=4'][k % 3] });
// Every rule beside the law, alone and with others.
const rules = ['die_by_chance=4', 'two_parents=any', 'two_parents=richest', 'least_child=5', 'keep_home=0.3,incumbency=1.5', 'keep_home=0.1', 'incumbency=4', 'wealth_guard=heads', 'catch_minds=1', 'living_minds=3', 'die_by_chance=4,two_parents=any,living_minds=4', 'two_parents=richest,least_child=5,keep_home=0.3,incumbency=1.5', 'springs=3', 'veins=on', 'springs=2,veins=on,trades=4', 'springs=2,veins=on,die_by_chance=5', 'ring_links=4,ring_moved=20', 'ring_links=4'];
const fits = more => l => { const c = answer(l, 'C'); return /springs|veins/.test(more) ? c === 4 : /wealth/.test(more) ? c === 3 && answer(l, 'D') === 2 : /home|incumb/.test(more) ? c === 3 : /catch/.test(more) ? c === 1 || c === 2 : true; };
rules.forEach((more, k) => { for (const m of [2, 6, 7]) { const own = laws.filter(fits(more)); jobs.push({ ...jobs[0], law: own[(k * 4801 + m * 977) % own.length], m, more }); } });
// These live long, and their size hardly depends on chance.
const same = ['C1F1P1-B0H3-X0-L0K1', 'C1F1P1-B0H3-X3-L0K1', 'C1F3P3-B0H1-X3-L1K0', 'C2D1F2P3-B0H3-X3-L0K0', 'C3D2F1P3-B0H3-X3-L2K1', 'C3D1F0P3-B0H3-X1-L3K0', 'C3D1F3P3-B0H3-X0-L1K0', 'C2D0F0P3-B0H2-X1-L1K0', 'C0P3-B0H3-X0-L1K0', 'C2D1F2P3-B0H3-X0-L0K0', 'C1F1P1-B0H4-X1-L0K1', 'C2D1F2P3-B0H4-X1-L0K0', 'C0P3-B0H4-X0-L4K0', 'C1F1P1-B0H3-X1-L4K0', 'C2D1F2P3-B0H4-X1-L4K0', 'C4F2P1-B0H3-X2-L0K0', 'C4F3P3-B0H4-X2-L5K0', 'C4F3P0-B1H1-X1-L6K0', 'C4F3P1-B0H3-X1-L2K0', 'C4F3P0-B0H3-X3-L1K0', 'C4F3P1-B0H4-X0-L4K0'].map(law => ({ law, m: 3, steps: 100, tokens: 1000, agents: 250, seeds: 5 }));
for (const law of ['C4F3P1-B0H3-X1-L2K0', 'C4F3P2-B0H4-X3-L0K0']) same.push({ law, m: 3, steps: 100, tokens: 1000, agents: 250, seeds: 5, more: 'trades=4' });
for (const [law, more, m = 3] of [['C1F1P1-B0H3-X0-L0K1', 'die_by_chance=5'], ['C1F1P1-B0H3-X0-L0K1', 'catch_minds=1,living_minds=5'], ['C2D1F2P3-B0H3-X3-L0K0', 'two_parents=any,die_by_chance=5'], ['C3D0F1P3-B0H3-X1-L1K0', 'keep_home=0.3,incumbency=1.5,least_child=10'], ['C3D2F3P1-B0H2-X0-L0K0', 'wealth_guard=heads'], ['C3D2F1P3-B0H3-X3-L2K1', 'ring_links=4,ring_moved=20'], ['C1F1P1-B0H3-X0-L0K1', 'ring_links=4,ring_moved=50'], ['C3D2F1P3-B1H2-X0-L2K2', 'wealth_guard=heads'], ['C4F3P0-B0H4-X3-L0K0', 'veins=on'], ['C4F2P0-B0H3-X0-L2K0', 'springs=8,veins=on'], ['C4F2P2-B0H4-X3-L2K0', 'springs=4,veins=on,die_by_chance=6'], ['C1F1P1-B0H3-X0-L0K1', 'die_by_chance=5', 7], ['C2D1F2P3-B0H3-X3-L0K0', 'die_by_chance=5', 7]]) same.push({ law, m, steps: 100, tokens: 1000, agents: 250, seeds: /springs/.test(more) ? 15 : 5, more });
// The engine says what a world is, the page makes its program from that.
const number = ({ law, m, more }, rest) => `${law}-M${m}${more ? `,${more}` : ''},${rest}`;
const worlds = new Map();
const world = job => { const k = number(job, 'seed=1'); if (!worlds.has(k)) worlds.set(k, plain(execFileSync(gol2, ['name', k]).toString().trim(), JSON.parse(execFileSync(gol2, ['settings', k]).toString()).is)); return worlds.get(k); };
const middle = v => v.sort((a, b) => a - b)[v.length >> 1];
let wrong = 0;
const say = t => { console.log(t); wrong++; };
async function play(job, seed) {
  const { steps, tokens, agents } = job, code = program(world(job), RPS).replace('= 1000, 250, 200', `= ${tokens}, ${agents}, ${steps}`).replace('import random\n', `import random\nrandom.seed(${seed})\n`);
  return +/agents (\d+)/.exec((await run(python, ['-c', code], { timeout: 60000 })).stdout)[1];
}
async function worker(list) {
  for (let job; (job = list.pop());) try {
    if (!parts(world(job)).every(p => p.say.length && p.code)) say(`${job.law}: a part without words or code`);
    if (!job.seeds) { await play(job, 1); continue; }
    const here = [], there = [];
    for (let s = 1; s <= job.seeds; s++) {
      here.push(await play(job, s));
      const out = (await run(gol2, ['run', number(job, `total_tokens=${job.tokens},seed=${s}`), String(job.steps)])).stdout.trim().split('\n').map(l => JSON.parse(l));
      there.push(out.findLast(l => l.readings).readings.agents);
    }
    const off = middle(here) / middle(there);
    if (off < 0.8 || off > 1.25) say(`${job.law}${job.more || ''} mind ${job.m}: ${middle(here)} agents in the sample program, ${middle(there)} in the engine`);
  } catch (e) { say(`${job.law}${job.more || ''} mind ${job.m}: ${(e.stderr || e.message).trim().split('\n').at(-1)}`); }
}
const all = [...jobs, ...same];
await Promise.all([worker(all), worker(all), worker(all)]);
console.log(wrong ? `${wrong} sample programs are wrong` : `${jobs.length} sample programs run, and ${same.length} build worlds of the engine's size`);
process.exit(wrong ? 1 : 0);
