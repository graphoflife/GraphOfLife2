// The research tree: what is asked, what came out, and which branches to follow.
import { data, el, local, metaLink, prose } from './dom.js';

export async function show(page, [asked]) {
  const [{ branches }, mine] = await Promise.all([data('tree'), local()]);
  const said = el('p', { class: 'note', role: 'status' });
  page.append(el('h1', {}, 'Research tree'),
    el('p', { class: 'lead' }, 'Each branch is one question, and opens with a summary that is kept up to date. Predictions are written before the worlds are played. Branches that are followed get four fifths of the computer’s time, the rest explores.'), metaLink(),
    el('p', { class: 'note', hidden: mine }, 'Choices are made on the author’s own computer. Here the tree can only be read.'), said,
    el('div', { class: 'branches' }, branches.map(b => {
      const box = el('details', { class: 'panel branch' }, el('summary', {}, `${b.id}  ${b.title}`),
        el('div', { class: 'sum' }, prose(b.summary)),
        el('p', { class: 'meta' }, `${b.status}, ${b.played} worlds played${b.minutes ? ` in ${b.minutes} minutes of processor time` : ''}. Recommended: ${b.recommendation}. Closest earlier work: ${b.closest}.`));
      if (mine) box.append(el('div', { class: 'row' }, ['follow', 'pause', 'close'].map(c => el('button', { 'aria-pressed': String(b.choice === c), onclick: async e => {
        const r = await fetch('api/choice', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ id: b.id, choice: b.choice === c ? 'none' : c }) });
        if (!r.ok) { said.textContent = `Not saved: ${await r.text()}`; return; }
        b.choice = b.choice === c ? 'none' : c;
        for (const x of e.target.parentElement.children) x.setAttribute('aria-pressed', String(x.textContent.toLowerCase() === b.choice));
        said.textContent = `Branch ${b.id}: ${b.choice === 'none' ? 'no choice, so the recommendation holds' : b.choice}.`;
      } }, c[0].toUpperCase() + c.slice(1)))));
      box.append(prose(b.text));
      return box;
    })));
  const boxes = page.querySelectorAll('.branch'), one = Math.max(0, branches.findIndex(b => b.id === asked));
  boxes[one]?.setAttribute('open', '');
  if (asked) boxes[one]?.scrollIntoView();
}
