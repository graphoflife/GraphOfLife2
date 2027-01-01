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
for (const f of ['index.html', 'css/style.css', 'css/fonts.css', 'css/home.css', 'css/themes.css', 'css/worldgen.css', 'css/world.css', 'css/cousin.css', 'css/learn.css']) {
  const text = readFileSync(site + f, 'utf8'), base = f.includes('/') ? 'css/' : '';
  for (const [, to] of text.matchAll(/(?:src|href)="([^"#]+)"|url\(([^)]+)\)/g).map(m => [0, m[1] || m[2]])) {
    if (/^mailto:/.test(to)) continue;
    if (/^https?:/.test(to)) say(`${f}: loads ${to} from elsewhere`);
    else if (!existsSync(site + base + to)) say(`${f}: no ${to}`);
  }
}
for (const f of ['worlds', 'atlas', 'tree', 'notebook', 'lab', 'compare', 'meta', 'simpler']) JSON.parse(readFileSync(`${site}data/${f}.json`));

// The meta-analysis: at most three A4 pages. Every branch stands in one of three groups by its weight, and none can take over the page.
const meta = JSON.parse(readFileSync(`${site}data/meta.json`)).text, words = t => t.split(/\s+/).filter(w => /\w/.test(w)).length;
const ids = JSON.parse(readFileSync(`${site}data/tree.json`)).branches.map(b => b.id), LONGEST = { page: 1450, finding: 42 };
if (/\{\w+\}/.test(meta)) say('meta: a number is missing');
if (words(meta) > LONGEST.page) say(`meta: ${words(meta)} words, and ${LONGEST.page} fit on three pages`);
const lists = Object.fromEntries(meta.split('\n## ').slice(1).map(s => [s.split('\n')[0], s.split('\n').filter(l => /^(- |\d+\. )/.test(l))]));
const shown = [];
for (const [name, most, longest] of [['The most telling branches', 5, 65], ['Worth knowing', 8, 40], ['In one line', 99, 22]]) {
  const list = lists[name] || [];
  if (list.length > most) say(`meta: "${name}" has ${list.length} branches, and room for ${most}`);
  for (const l of list) {
    const [, id] = /^- \*\*([A-Z])\. /.exec(l) || [], [, sure] = /\*\((shown|in part|not shown|a hint|under way)\)\*$/.exec(l) || [];
    if (!id || !sure) say(`meta: which branch, and how sure? ${l.slice(0, 60)}`);
    if (words(l) > longest) say(`meta: ${id} has ${words(l)} words, and "${name}" allows ${longest}`);
    if (sure === 'under way' && name !== 'In one line') say(`meta: ${id} has no result yet, so it belongs to the last group`);
    shown.push(id);
  }
}
if (shown.toSorted().join() !== ids.toSorted().join()) say(`meta: shown are ${shown.toSorted().join()}, but the branches are ${ids.join()}`);
const from = l => /\(([A-Z](?:, [A-Z])*)\)$/.exec(l)?.[1].split(', ') || [], named = [];
for (const [name, most, least] of [['What several branches agree on', 6, 2], ['What turned out wrong', 4, 0], ['Where we may be blind', 4, 0], ['What is still open', 3, 0]]) {
  const list = lists[name];
  if (!list?.length || list.length > most) say(`meta: "${name}" has ${list?.length ?? 0} points, 1 to ${most} are allowed`);
  for (const l of list || []) {
    if (words(l) > LONGEST.finding) say(`meta: too long, ${words(l)} words: ${l.slice(0, 60)}`);
    if (from(l).length < least) say(`meta: needs ${least} branches: ${l.slice(0, 60)}`);
    named.push(...from(l));
  }
}
for (const id of new Set(named)) {
  if (!ids.includes(id)) say(`meta: there is no branch ${id}`);
  if (named.filter(x => x === id).length > 3) say(`meta: branch ${id} is named more than three times`);
}

// Every branch opens with a short summary. It must name the newest experiment of its branch, so it cannot be forgotten.
for (const { id, summary, text } of JSON.parse(readFileSync(`${site}data/tree.json`)).branches) {
  for (const part of ['Asked', 'Found', 'Open', 'Stands']) if (!summary.includes(`- **${part}:** `)) say(`tree: the summary of ${id} does not say "${part}"`);
  if (words(summary) > 130) say(`tree: the summary of ${id} has ${words(summary)} words, and 130 are allowed`);
  const newest = Math.max(...[...text.matchAll(new RegExp(`^(?:#+ |\\*\\*)${id}(\\d+)\\b`, 'gm'))].map(m => +m[1]));
  if (!summary.includes(`*Covers all up to ${id}${newest}. Updated on `)) say(`tree: the summary of ${id} does not cover ${id}${newest}, its newest experiment`);
}
if (wrong) process.exit(1);
console.log('the site is whole');
