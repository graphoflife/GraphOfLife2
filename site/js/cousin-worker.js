// The work of the page Cousin, off the page. One worker plays a world to a step and then searches for its cousin (engine/src/cousin.rs).
// Two more lay the two networks out from their links alone, both in the same way, so that they can be compared.
import { engine } from './life-engine.js';
import { LiveWorld } from './world.js';

const file = new URL('../gol2.wasm', import.meta.url);
/** More links than this are too many for a browser. Then the world is taken as it stands. */
export const MANY = 500_000;

/** Everything the page may ask. `one` is the engine as life-engine.js gives it. */
export function asks(one, clock = performance) {
  const { gol } = one, places = n => ({ places: new Float32Array(gol.memory.buffer, gol.spots_at(), n * 3).slice() });
  /** Writes links to where the engine looks for them. Its memory may grow by that, so it is asked for afterwards. */
  const put = links => { const at = gol.cousin_links(links.length / 2); new Uint32Array(gol.memory.buffer, at, links.length).set(links); };
  let best = null;
  const about = () => ({ step: gol.life_now(), agents: gol.life_agents(), links: gol.life_links(), over: gol.life_agents() < 2, many: gol.life_links() > MANY });
  return {
    world: text => ({ address: one.open(text).address, ...about() }),
    /** Plays on to a step, but no longer than so many milliseconds. */
    play([until, ms]) {
      const end = clock.now() + ms;
      while (gol.life_now() < until && !about().over && !about().many) {
        for (let k = 0, n = gol.life_begin(); k < n; k++) gol.life_play(k);
        gol.life_finish();
        if (clock.now() > end) break;
      }
      return about();
    },
    net: () => one.net(),
    /** Begins a search. It always has the same luck, so the same network has the same cousin after as many rounds. */
    seek({ n, links }) { put(links); best = null; return { state: JSON.parse(one.said(gol.cousin_open(0, n, 1, 0))) }; },
    /** Goes on for about so many milliseconds. `found` says in which rounds a better one came, and how near it was. */
    rounds(ms) {
      const end = clock.now() + ms, found = [];
      let state;
      do {
        state = JSON.parse(one.said(gol.cousin_round()));
        if (state.best !== best) { best = state.best; found.push([state.round, state.distance]); }
      } while (clock.now() < end);
      return { state, found };
    },
    compared: () => JSON.parse(one.said(gol.cousin_compared())),
    lay({ n, links }) { put(links); return places(gol.loose_open(n)); },
    relax: times => places(gol.loose_lay(times)),
    /** What a colour needs and what takes a moment. */
    colour([name, n, links]) {
      if (name === 'loops') return { rings: LiveWorld.prototype.loops(n, links) };
      const spots = new Float32Array(n * 10);
      for (let i = 0; i < n; i++) spots[i * 10 + 8] = i;
      return { groups: LiveWorld.prototype.pieces(n, links, spots) };
    },
  };
}

if (typeof WorkerGlobalScope !== 'undefined') {
  let ready = null, row = Promise.resolve();
  onmessage = ({ data: [id, ask, what] }) => {
    row = row.then(async () => {
      try {
        ready ||= fetch(file).then(engine).then(one => asks(one));
        postMessage([id, (await ready)[ask](what)]);
      } catch (error) {
        // After it ran out of memory nothing in the engine can be trusted any more.
        const full = error instanceof WebAssembly.RuntimeError;
        if (full) ready = null;
        postMessage([id, { wrong: full ? 'this network is too large for the browser' : error.message }]);
      }
    });
  };
}
