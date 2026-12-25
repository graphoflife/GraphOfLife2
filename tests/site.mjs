// The site's files: every script parses, every local link leads somewhere, nothing comes from elsewhere.
import { readdirSync, readFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const site = new URL('../site/', import.meta.url).pathname;
let wrong = 0;
const say = t => { console.log(t); wrong++; };
for (const f of readdirSync(`${site}js`).filter(f => f.endsWith('.js'))) {
  const text = readFileSync(`${site}js/${f}`, 'utf8');
  try { execFileSync('node', ['--input-type=module', '--check'], { input: text, stdio: ['pipe', 'pipe', 'pipe'] }); } catch (e) { say(`${f}: ${e.stderr}`); }
  for (const [, to] of text.matchAll(/(?:from|import\()\s*'(\.[^']+)'/g)) if (!existsSync(`${site}js/${to}`)) say(`${f}: no ${to}`);
}
for (const f of ['index.html', 'css/style.css', 'css/fonts.css', 'css/home.css', 'css/themes.css']) {
  const text = readFileSync(site + f, 'utf8'), base = f.includes('/') ? 'css/' : '';
  for (const [, to] of text.matchAll(/(?:src|href)="([^"#]+)"|url\(([^)]+)\)/g).map(m => [0, m[1] || m[2]])) {
    if (/^mailto:/.test(to)) continue;
    if (/^https?:/.test(to)) say(`${f}: loads ${to} from elsewhere`);
    else if (!existsSync(site + base + to)) say(`${f}: no ${to}`);
  }
}
for (const f of ['atlas', 'tree', 'notebook', 'lab', 'compare', 'meta']) JSON.parse(readFileSync(`${site}data/${f}.json`));

// The meta-analysis: at most three A4 pages (printed with rows of full length, 1,500 words fit and 1,600 do not), the same room for every branch, and no room for what is merely new.
const meta = JSON.parse(readFileSync(`${site}data/meta.json`)).text, words = t => t.split(/\s+/).filter(w => /\w/.test(w)).length;
const ids = JSON.parse(readFileSync(`${site}data/tree.json`)).branches.map(b => b.id), LONGEST = { page: 1450, row: 34, finding: 42 };
if (/\{\w+\}/.test(meta)) say('meta: a number is missing');
if (words(meta) > LONGEST.page) say(`meta: ${words(meta)} words, and ${LONGEST.page} fit on three pages`);
const rows = meta.split('\n').filter(l => /^\| [A-Z] \|/.test(l));
if (rows.map(r => r[2]).join() !== ids.join()) say(`meta: rows for ${rows.map(r => r[2]).join()}, but the branches are ${ids.join()}`);
for (const r of rows) {
  if (words(r) > LONGEST.row) say(`meta: the row of ${r[2]} has ${words(r)} words, not ${LONGEST.row}`);
  if (!/\| (shown|in part|not shown|a hint|under way) \|$/.test(r)) say(`meta: the row of ${r[2]} does not say how sure it is`);
}
const lists = Object.fromEntries(meta.split('\n## ').slice(1).map(s => [s.split('\n')[0], s.split('\n').filter(l => /^(- |\d+\. )/.test(l))]));
const from = l => /\(([A-Z](?:, [A-Z])*)\)$/.exec(l)?.[1].split(', ') || [];
for (const [name, most, least] of [['What several branches agree on', 6, 2], ['What one branch alone has shown', 4, 1], ['What turned out wrong', 4, 0], ['Where we may be blind', 4, 0], ['What is still open', 3, 0]]) {
  const list = lists[name];
  if (!list?.length || list.length > most) say(`meta: "${name}" has ${list?.length ?? 0} points, 1 to ${most} are allowed`);
  for (const l of list || []) {
    if (words(l) > LONGEST.finding) say(`meta: too long, ${words(l)} words: ${l.slice(0, 60)}`);
    if (from(l).length < least) say(`meta: needs ${least} branch${least > 1 ? 'es' : ''}: ${l.slice(0, 60)}`);
  }
}
const named = Object.values(lists).flat().flatMap(from);
for (const id of new Set(named)) {
  if (!ids.includes(id)) say(`meta: there is no branch ${id}`);
  if (named.filter(x => x === id).length > 3) say(`meta: branch ${id} is named more than three times`);
}
if (wrong) process.exit(1);
console.log('the site is whole');
