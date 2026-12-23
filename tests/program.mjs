// The sample programs on the page Learn: they run, keep every token, and build worlds of the same size as the engine's.
//   node tests/program.mjs [how many laws] [python]
import { program, parts } from '../site/js/explain.js';
import { execFile, execFileSync } from 'node:child_process';
import { promisify } from 'node:util';
const run = promisify(execFile), root = new URL('../', import.meta.url).pathname, gol2 = process.env.GOL2 || `${root}engine/target/release/gol2`;
const many = +(process.argv[2] ?? 60), python = process.argv[3] ?? 'python3', RPS = [[0, 1, -1], [-1, 0, 1], [1, -1, 0]];
const laws = execFileSync(gol2, ['laws'], { maxBuffer: 1e8 }).toString().trim().split('\n');
const jobs = Array.from({ length: many }, (_, k) => ({ law: laws[(k * 7919 + 13) % laws.length], m: k % 7, steps: 25, tokens: 200, agents: 50 }));
// Laws in which food runs downhill come last in the list, so some are added here.
const flows = laws.filter(l => l[0] === '4');
for (let k = 0; k < 14; k++) jobs.push({ ...jobs[0], law: flows[(k * 787 + 5) % flows.length], m: k % 7, y: [0, 0, 4][k % 3] });
// These live long, and their size hardly depends on chance.
const same = ['101103001', '101103301', '103301310', '212303300', '321303321', '310303130', '313303010', '200302110', '000303010', '212303000', '101104101', '212304100', '000304040', '101103140', '212304140', '402103200', '403304250', '403011160', '403103120', '403003310', '403104040'].map(law => ({ law, m: 3, steps: 100, tokens: 1000, agents: 250, seeds: 5 }));
for (const law of ['403103120', '403204300']) same.push({ law, m: 3, steps: 100, tokens: 1000, agents: 250, seeds: 5, y: 4 });
const middle = v => v.sort((a, b) => a - b)[v.length >> 1];
let wrong = 0;
const say = t => { console.log(t); wrong++; };
async function play({ law, m, steps, tokens, agents, y = 0 }, seed) {
  const g = law[0] === '1' ? 8 : 0;
  const code = program({ law, g, m, u: 4, t: tokens, s: seed, y }, RPS).replace('= 1000, 250, 200', `= ${tokens}, ${agents}, ${steps}`).replace('import random\n', `import random\nrandom.seed(${seed})\n`);
  return +/agents (\d+)/.exec((await run(python, ['-c', code], { timeout: 60000 })).stdout)[1];
}
async function worker(list) {
  for (let job; (job = list.pop());) try {
    if (!parts(job.law, job.m, 5, job.y).every(p => p.say.length && p.code)) say(`${job.law}: a part without words or code`);
    if (!job.seeds) { await play(job, 1); continue; }
    const here = [], there = [];
    for (let s = 1; s <= job.seeds; s++) {
      here.push(await play(job, s));
      const out = (await run(gol2, ['run', `${job.law}-g${job.law[0] === '1' ? 8 : 0}-m3-u4-t${job.tokens}-s${s}${job.y ? `-y${job.y}` : ''}`, String(job.steps)])).stdout.trim().split('\n').map(l => JSON.parse(l));
      there.push(out.findLast(l => l.readings).readings.agents);
    }
    const off = middle(here) / middle(there);
    if (off < 0.8 || off > 1.25) say(`${job.law}: ${middle(here)} agents in the sample program, ${middle(there)} in the engine`);
  } catch (e) { say(`${job.law} mind ${job.m}: ${(e.stderr || e.message).trim().split('\n').at(-1)}`); }
}
const all = [...jobs, ...same];
await Promise.all([worker(all), worker(all), worker(all)]);
console.log(wrong ? `${wrong} sample programs are wrong` : `${jobs.length} sample programs run, and ${same.length} build worlds of the engine's size`);
process.exit(wrong ? 1 : 0);
