// The button "This one is interesting": a world and a short remark are kept on this computer. Only the lab's own server answers, so the button is hidden elsewhere.
import { el, local } from './dom.js';

/** `now` gives the number of the open world and its step. */
export function keeping(now) {
  const remark = el('input', { 'aria-label': 'A short remark', placeholder: 'What is interesting? (may stay empty)', maxlength: '300' }), said = el('p', { class: 'note', role: 'status' }), list = el('ul');
  const form = el('form', { class: 'keep', hidden: true, onsubmit: async e => {
    e.preventDefault();
    try {
      const r = await fetch('api/interesting', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ ...now(), remark: remark.value.trim() }) });
      if (!r.ok) throw new Error(await r.json());
      remark.value = '';
      await fill();
      said.textContent = 'Kept on this computer.';
    } catch (e) { said.textContent = `It could not be kept: ${e.message}`; }
  } }, el('div', { class: 'row' }, remark, el('button', { class: 'main' }, 'Keep it')), said, list);
  const button = el('button', { type: 'button', hidden: true, 'aria-expanded': 'false', onclick: () => { form.hidden = !form.hidden; button.setAttribute('aria-expanded', String(!form.hidden)); said.textContent = ''; if (!form.hidden) { fill(); remark.focus(); } } }, '★ This one is interesting');
  async function fill() {
    const all = await fetch('api/interesting').then(r => r.json()).catch(() => []);
    const route = location.hash.split('/')[1];
    list.replaceChildren(...all.slice(0, 12).map(w => el('li', {}, el('a', { href: `#/${route}/${w.number}` }, w.number), ` step ${w.step.toLocaleString('en-US')}${w.remark ? ` – ${w.remark}` : ''}`)));
  }
  local().then(home => { button.hidden = !home; });
  return { button, form };
}
