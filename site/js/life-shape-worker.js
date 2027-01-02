// Measures the shape of a network, off the page and beside the world that plays (engine/src/shape.rs).
import { engine } from './life-engine.js';

const ready = fetch(new URL('../gol2.wasm', import.meta.url)).then(engine);
onmessage = async ({ data: { n, links, step, turn } }) => {
  const one = await ready, from = performance.now(), shape = one.shape({ n, links });
  postMessage({ shape, step, turn, ms: performance.now() - from });
};
