// Short findings in simple English.
import { data, el, metaLink, prose } from './dom.js';

export async function show(page, [name]) {
  const { notes } = await data('notebook');
  const note = notes.find(n => n.name === name);
  if (note) { page.append(el('p', {}, el('a', { href: '#/notebook' }, 'All notes')), prose(note.text)); return; }
  page.append(el('h1', {}, 'Notebook'), el('p', { class: 'lead' }, 'What was found, and how sure it is.'), metaLink(),
    el('div', { class: 'branches' }, notes.map(n => el('a', { class: 'panel', href: `#/notebook/${n.name}`, style: 'text-decoration:none' }, el('h2', {}, n.title), el('span', { class: 'note' }, n.lead)))));
}
