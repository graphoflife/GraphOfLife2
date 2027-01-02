// The engine as JavaScript calls it: numbers and words in, drawings and readings out. Used by life-worker.js and by the tests.

/** `source` is the program: bytes, or the answer of `fetch`. */
export async function engine(source) {
  const { instance: { exports: gol } } = source instanceof Uint8Array ? await WebAssembly.instantiate(source, {})
    : await WebAssembly.instantiateStreaming(source.clone(), {}).catch(async () => WebAssembly.instantiate(await source.arrayBuffer(), {}));
  const send = text => { const given = new TextEncoder().encode(text).slice(0, 16384); new Uint8Array(gol.memory.buffer, gol.inbox(), given.length).set(given); return given.length; };
  /** A length below zero stands before a mistake. */
  const said = n => { const text = new TextDecoder().decode(new Uint8Array(gol.memory.buffer, gol.text_at(), Math.abs(n))); if (n < 0) throw new Error(text); return text; };
  /** Writes links to where the engine looks for them. Its memory may grow by that, so it is asked for afterwards. */
  const put = links => { const at = gol.cousin_links(links.length / 2); new Uint32Array(gol.memory.buffer, at, links.length).set(links); };
  const numbers = (kind, at, n) => new kind(gol.memory.buffer, at, n).slice();
  return {
    gol,
    /** What stands behind a length that the engine gave back. */
    said,
    put,
    /** The shape of any network of `n` agents (engine/src/shape.rs). */
    shape({ n, links }) { put(links); return JSON.parse(said(gol.life_shape(n))); },
    /** Settings, groups, phases, examples: see engine/src/life/menu.rs. */
    table: () => JSON.parse(said(gol.life_table())),
    /** The number and all settings of a world. A mistake is thrown in words. */
    fit: text => JSON.parse(said(gol.life_fit(send(text)))),
    open: (text, flat = false) => JSON.parse(said(gol.life_open(send(text), flat))),
    /** The number of a world by chance, with as many tokens as `like`. */
    any: (like, limits, luck) => said(gol.life_any(send(`${like}\n${limits}`), luck)),
    program: () => said(gol.life_program()),
    /** For the page Learn: what a world and its phases say, the first steps of a small one picture by picture (engine/src/life/story.rs), and its program. */
    learn: text => JSON.parse(said(gol.life_learn(send(text)))),
    film: (text, steps) => JSON.parse(said(gol.life_film(send(text), steps))),
    text: text => said(gol.life_text(send(text))),
    read: () => JSON.parse(said(gol.life_read())),
    all: () => JSON.parse(said(gol.life_all())),
    level(k, twin) { const n = gol.life_level(k, twin); return { level: k, twin, n, links: numbers(Uint32Array, gol.links_at(), gol.links_count() * 2), spots: numbers(Float32Array, gol.spots_at(), n * 3) }; },
    state: () => said(gol.life_state()),
    /** Plays one step. Adds the milliseconds of each phase to `spent`; what belongs to no phase comes last. */
    step(spent, clock = performance) {
      let from = clock.now();
      const lap = k => { const now = clock.now(); spent[k] += now - from; from = now; };
      const n = gol.life_begin(), last = spent.length - 1;
      lap(last);
      for (let k = 0; k < n; k++) lap(gol.life_play(k));
      gol.life_finish();
      lap(last);
      gol.life_follow();
    },
    /** The links alone, between agents numbered as on the laptop. */
    net() { const n = gol.life_net(); return { n, step: gol.life_now(), links: numbers(Uint32Array, gol.links_at(), gol.links_count() * 2) }; },
    draw() {
      const n = gol.life_draw(), m = gol.links_count(), wide = gol.widths_count();
      return { n, step: gol.life_now(), still: gol.life_still(), spots: numbers(Float32Array, gol.spots_at(), n * 10), links: numbers(Uint32Array, gol.links_at(), m * 2), widths: wide ? numbers(Uint8Array, gol.widths_at(), wide) : null };
    },
  };
}
