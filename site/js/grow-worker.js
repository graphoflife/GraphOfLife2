// Grows graphs from points in a box, off the page (engine/src/geo.rs). It holds the last one, so that other links can be tried on the same points.
import { LiveWorld } from './world.js';

const file = new URL('../gol2.wasm', import.meta.url);
let module = null, gol = null, n = 0;
/** The engine from the start. Also after it ran out of memory: then nothing in it can be trusted any more. */
async function begin() {
  module ||= await WebAssembly.compile(await (await fetch(file)).arrayBuffer());
  gol = (await WebAssembly.instantiate(module, {})).exports;
  n = 0;
}
const words = size => new TextDecoder().decode(new Uint8Array(gol.memory.buffer, gol.text_at(), Math.abs(size)));
const send = text => { const given = new TextEncoder().encode(text).slice(0, 2048); new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(given); return given.length; };
const floats = size => new Float32Array(gol.memory.buffer, gol.spots_at(), size).slice();
const pairs = () => new Uint32Array(gol.memory.buffer, gol.links_at(), gol.links_count() * 2).slice();

const asks = {
  table: () => ({ table: JSON.parse(words(gol.grow_table())) }),
  open(text) {
    const from = performance.now(), size = gol.grow_open(send(text)), ms = performance.now() - from;
    if (size < 0) return { wrong: words(size) };
    const { told, grown } = JSON.parse(words(size));
    n = gol.grow_draw();
    return { grown: { ...grown, told, ms, n, spots: floats(n * 5), links: pairs() } };
  },
  /** Where the points of a graph go if only its links count: first this, then `relax` again and again. */
  lay(text) { const size = gol.grow_open(send(text)); return size < 0 ? { wrong: words(size) } : { places: floats(gol.grow_lay(gol.grow_lay(0) > 20000 ? 2 : 30) * 3) }; },
  relax: rounds => ({ places: floats(gol.grow_lay(rounds) * 3) }),
  /** Rules by chance. `luck` is any whole number. */
  any: ([text, luck]) => { const size = gol.grow_any(send(text), luck); return size < 0 ? { wrong: words(size) } : { number: words(size) }; },
  slice([z, side]) { const size = gol.grow_slice(z, side); return { slice: { z, side, density: size ? floats(size) : null } }; },
  /** What a colour needs and what takes a moment. */
  colour(name) {
    if (name === 'crowds') return { colour: { name, crowds: floats(gol.grow_crowds()) } };
    gol.grow_draw();
    return { colour: { name, rings: LiveWorld.prototype.loops(n, pairs()) } };
  },
};

let row = Promise.resolve();
onmessage = ({ data: [id, ask, what] }) => {
  row = row.then(async () => {
    try {
      if (!gol) await begin();
      postMessage([id, asks[ask](what)]);
    } catch (error) {
      gol = null;
      postMessage([id, { wrong: error instanceof WebAssembly.RuntimeError ? 'this graph is too large for the browser. Take fewer points or fewer links' : `the engine could not start: ${error.message}` }]);
    }
  });
};
