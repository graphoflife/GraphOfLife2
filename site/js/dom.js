/** Small helpers for building pages. */
export function el(tag, props = {}, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (k === 'class') e.className = v;
    else if (k in e && k !== 'list' && typeof v !== 'string') e[k] = v;
    else e.setAttribute(k, v === true ? '' : v);
  }
  e.append(...children.flat().filter(c => c !== null && c !== undefined && c !== false));
  return e;
}
export const number = (v, digits = 2) => v === undefined || Number.isNaN(v) ? '–' : Math.abs(v) >= 100 ? Math.round(v).toLocaleString('en-US') : String(+v.toFixed(digits));
export async function data(name) {
  const r = await fetch(`data/${name}.json`, { cache: 'no-cache' });
  if (!r.ok) throw new Error(`${name} is not there yet`);
  return r.json();
}
/** The lab's own computer answers; the public site does not. */
let here = null;
export const local = () => here ||= (['localhost', '127.0.0.1'].includes(location.hostname) ? fetch('api/lab').then(r => r.ok, () => false) : Promise.resolve(false));

/** Very plain Markdown: headings, paragraphs, lists, tables, bold, code, links. */
export function prose(text) {
  const box = el('div', { class: 'prose' });
  const inline = s => {
    const out = [];
    let rest = s;
    const find = /\*\*(.+?)\*\*|`([^`]+)`|\[([^\]]+)\]\(([^)\s]+)\)|\*([^*]+)\*/;
    for (let m; (m = find.exec(rest)); rest = rest.slice(m.index + m[0].length)) {
      out.push(rest.slice(0, m.index));
      if (m[1]) out.push(el('strong', {}, ...inline(m[1])));
      else if (m[2]) {
        // The number of a world leads to that world, on the page of its engine.
        const page = /^O[\w.]+(-[A-Z][\w.:]*)*-T\d+-S\d+$/.test(m[2]) ? 'world' : /^C\d[\w.:]*(-[A-Z][\w.:]*)*-T\d+-S\d+$|^(B1|B2|gol-1)(,[a-z_]+=[\w.-]+)+$/.test(m[2]) ? 'old-world' : '';
        out.push(page ? el('a', { href: `#/${page}/${m[2]}` }, el('code', {}, m[2])) : el('code', {}, m[2]));
      }
      else if (m[3]) out.push(/^(https?:|#)/.test(m[4]) ? el('a', { href: m[4] }, m[3]) : m[3]);
      else out.push(el('em', {}, m[5]));
    }
    out.push(rest);
    return out;
  };
  for (const block of text.trim().split(/\n{2,}/)) {
    const lines = block.split('\n');
    const h = /^(#{1,4}) (.*)/.exec(lines[0]);
    if (h) { box.append(el(`h${Math.min(4, h[1].length + 1)}`, {}, ...inline(h[2]))); lines.shift(); }
    if (!lines.length) continue;
    if (lines[0].startsWith('|')) {
      const cells = l => l.replace(/^\||\|$/g, '').split('|').map(c => c.trim());
      box.append(el('div', { class: 'scroll' }, el('table', {}, el('thead', {}, el('tr', {}, cells(lines[0]).map(c => el('th', {}, ...inline(c))))),
        el('tbody', {}, lines.slice(2).map(l => el('tr', {}, cells(l).map(c => el('td', {}, ...inline(c)))))))));
    } else if (/^(- |\d+\. )/.test(lines[0])) {
      const items = [];
      for (const l of lines) /^(- |\d+\. )/.test(l) ? items.push(l.replace(/^(- |\d+\. )/, '')) : items.push(`${items.pop()} ${l.trim()}`);
      box.append(el(lines[0].startsWith('- ') ? 'ul' : 'ol', {}, items.map(i => el('li', {}, ...inline(i)))));
    } else box.append(el('p', {}, ...inline(lines.join(' '))));
  }
  return box;
}

/** The way to the page that sums up all branches. It stands above the notes and above the tree. */
export const metaLink = () => el('p', {}, el('a', { class: 'panel meta-link', href: '#/meta' }, el('strong', {}, 'Meta-analysis'), el('span', { class: 'note' }, 'All branches on at most three pages, the most telling ones first.')));
