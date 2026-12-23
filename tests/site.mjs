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
for (const f of ['atlas', 'tree', 'notebook', 'lab', 'compare']) JSON.parse(readFileSync(`${site}data/${f}.json`));
if (wrong) process.exit(1);
console.log('the site is whole');
