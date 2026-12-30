// The pages, one at a time, chosen by the address after the #.
import * as home from './home.js';

const pages = {
  world: () => import('./page-world.js'), life: () => import('./page-life.js'), 'old-world': () => import('./page-world.js'), space: () => import('./page-space.js'), worldgen: () => import('./page-worldgen.js'), learn: () => import('./page-learn.js'), structure: () => import('./page-structure.js'), atlas: () => import('./page-old-atlas.js'), 'life-atlas': () => import('./page-atlas.js'), 'old-atlas': () => import('./page-old-atlas.js'), compare: () => import('./page-compare.js'), cousin: () => import('./page-cousin.js'),
  tree: () => import('./page-tree.js'), notebook: () => import('./page-notebook.js'), meta: () => import('./page-meta.js'), lab: () => import('./page-lab.js'),
};
const page = document.getElementById('page'), front = document.getElementById('view-home'), nav = document.getElementById('nav');
let leave = null, turn = 0;

async function show() {
  const mine = ++turn, [name, ...rest] = location.hash.replace(/^#\/?/, '').split('/');
  leave?.();
  leave = null;
  page.replaceChildren();
  for (const a of nav.children) a.toggleAttribute('aria-current', a.dataset.page === name);
  close();
  const isHome = !pages[name];
  front.hidden = !isHome; front.classList.toggle('active', isHome); page.hidden = isHome;
  document.title = isHome ? 'Graph of Life' : name === 'meta' ? 'Meta-analysis · Graph of Life' : name === 'old-world' ? 'World, old engine · Graph of Life' : name === 'old-atlas' ? 'The old Atlas · Graph of Life' : name === 'worldgen' ? '3DWorldGen · Graph of Life' : name === 'cousin' ? '3DWorldGen cousin · Graph of Life' : `${name[0].toUpperCase()}${name.slice(1)} · Graph of Life`;
  home.setActive(isHome);
  if (isHome) return;
  page.className = `view ${{ life: 'page-world page-life', 'old-world': 'page-world' }[name] || `page-${name}`}`;
  scrollTo(0, 0);
  try {
    const module = await pages[name]();
    if (mine !== turn) return;
    const left = await module.show(page, rest.map(decodeURIComponent));
    if (mine === turn) leave = left; else left?.();
  } catch (error) {
    console.error(error);
    if (mine === turn) page.append(Object.assign(document.createElement('p'), { className: 'note', textContent: `This page could not open: ${error.message}` }));
  }
}

const button = document.getElementById('menuButton');
function close() { nav.classList.remove('open'); button.setAttribute('aria-expanded', 'false'); }
button.addEventListener('click', () => button.setAttribute('aria-expanded', String(nav.classList.toggle('open'))));

const swatches = [...document.querySelectorAll('#themeSwitch button')];
const mark = () => { const now = document.documentElement.dataset.theme || 'obsidian'; for (const b of swatches) b.setAttribute('aria-pressed', String(b.dataset.theme === now)); };
for (const b of swatches) b.addEventListener('click', () => {
  if (b.dataset.theme === 'obsidian') delete document.documentElement.dataset.theme; else document.documentElement.dataset.theme = b.dataset.theme;
  try { localStorage.setItem('gol.theme', b.dataset.theme); } catch { /* a private window keeps it for the visit */ }
  mark(); Ink.reset();
  dispatchEvent(new CustomEvent('themechange'));
});
mark();

const bar = document.getElementById('bar');
new ResizeObserver(() => document.documentElement.style.setProperty('--topbar-h', `${bar.offsetHeight}px`)).observe(bar);
home.init();
addEventListener('hashchange', show);
show();
