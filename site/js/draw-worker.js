// Draws a random world off the page, while the world that is open lives on.
import { draw } from './draw.js';

onmessage = async ({ data: limits }) => {
  try {
    const { instance: { exports: gol } } = await WebAssembly.instantiate(await (await fetch(new URL('../gol2.wasm', import.meta.url))).arrayBuffer(), {});
    const fit = text => {
      const given = new TextEncoder().encode(text);
      new Uint8Array(gol.memory.buffer, gol.inbox(), 2048).set(given);
      const n = gol.fit(given.length), said = new TextDecoder().decode(new Uint8Array(gol.memory.buffer, gol.text_at(), Math.abs(n)));
      if (n < 0) return null;
      const { address, told } = JSON.parse(said);
      return { address, is: told.is };
    };
    const { address, failed } = draw(fit, limits);
    postMessage({ address, failed });
  } catch (e) { postMessage({ wrong: e.message }); }
};
