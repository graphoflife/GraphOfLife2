// Just enough of a page for menus to be built and used without a browser.
class Part extends EventTarget {
  constructor(tag) { super(); this.tag = tag; this.children = []; this.attributes = {}; this.className = ''; this.style = {}; this.dataset = {}; this.parentNode = null; }
  get classList() { const all = () => new Set(this.className.split(' ').filter(Boolean)), set = s => { this.className = [...s].join(' '); }; return { add: c => set(all().add(c)), remove: c => { const s = all(); s.delete(c); set(s); }, contains: c => all().has(c), toggle: (c, on = !all().has(c)) => { const s = all(); if (on) s.add(c); else s.delete(c); set(s); } }; }
  setAttribute(k, v) { this.attributes[k] = v; }
  getAttribute(k) { return this.attributes[k]; }
  toggleAttribute(k, on) { if (on) this.attributes[k] = ''; else delete this.attributes[k]; }
  append(...list) { for (const c of list) { const e = c instanceof Part ? c : Object.assign(new Part('#text'), { text: String(c) }); e.parentNode = this; this.children.push(e); } }
  replaceChildren(...list) { this.children = []; this.append(...list); }
  after(e) { const all = this.parentNode.children; e.parentNode = this.parentNode; all.splice(all.indexOf(this) + 1, 0, e); }
  get textContent() { return this.tag === '#text' ? this.text : this.children.map(c => c.textContent).join(''); }
  set textContent(t) { this.replaceChildren(t); }
  get lastChild() { return this.children.at(-1); }
  /** The value of a menu is its chosen answer. Like in a browser it cannot be one that is not there. */
  get value() { return this.tag === 'select' ? this.chosen ?? this.children.find(c => c.selected !== false && c.selected)?.value ?? this.children[0]?.value ?? '' : this.tag === 'option' ? this.attributes.value ?? this.textContent : this.typed ?? ''; }
  set value(v) { if (this.tag === 'select') this.chosen = this.children.some(c => c.value === v) ? v : ''; else this.typed = v; }
  get selectedOptions() { return this.children.filter(c => c.value === this.value); }
  all(test) { return this.children.flatMap(c => [...test(c) ? [c] : [], ...c.all(test)]); }
  querySelectorAll(s) { return this.all(e => s[0] === '.' ? e.classList.contains(s.slice(1)) : e.tag === s); }
  querySelector(s) { return this.querySelectorAll(s)[0] ?? null; }
  focus() {}
}
globalThis.document = { createElement: tag => new Part(tag) };
globalThis.addEventListener ||= () => {};
export const fire = (part, name) => part.dispatchEvent(new Event(name));
