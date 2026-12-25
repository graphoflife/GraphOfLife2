// All research branches on at most three pages. The text is META.md; tests/site.mjs keeps it short and fair.
import { data, el, prose } from './dom.js';

export async function show(page) {
  const { text } = await data('meta');
  page.append(prose(text), el('p', { class: 'row no-print' }, el('button', { onclick: () => print() }, 'Print, or save as PDF')));
}
