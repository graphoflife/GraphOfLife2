// Runs the engine off the page. One worker holds one world.
let gol, memory;
const ready = WebAssembly.instantiateStreaming(fetch(new URL('../gol2.wasm', import.meta.url)), {})
  .catch(async () => WebAssembly.instantiate(await (await fetch(new URL('../gol2.wasm', import.meta.url))).arrayBuffer(), {}))
  .then(w => { gol = w.instance.exports; memory = gol.memory; });

const words = n => new TextDecoder().decode(new Uint8Array(memory.buffer, gol.text_at(), n));
let open = false, playing = false, speed = 8, owed = 0, last = 0, timer = null, calm = 0, spent = 0, taken = 0;

function draw() {
  const n = gol.draw(), m = gol.links_count();
  const spots = new Float32Array(memory.buffer, gol.spots_at(), n * 10).slice();
  const links = new Uint32Array(memory.buffer, gol.links_at(), m * 2).slice();
  const wide = gol.widths_count(), widths = wide ? new Uint8Array(memory.buffer, gol.widths_at(), wide).slice() : null;
  postMessage({ draw: { n, step: gol.now(), still: gol.still(), spots, links, widths } }, [spots.buffer, links.buffer]);
}

// The time of the steps alone, without the picture. The clock of a browser is coarse, so several steps are averaged.
function step(n) { const from = performance.now(), first = gol.now(); gol.step(n); spent += performance.now() - from; taken += gol.now() - first; }

function lives() {
  const r = JSON.parse(words(gol.read_lives()));
  if (taken) r.step_ms = spent / taken;
  spent = taken = 0;
  postMessage({ lives: r, step: gol.now() });
}

function loop() {
  const now = performance.now();
  if (playing) {
    owed = Math.min(owed + (now - last) / 1000 * speed, speed / 4 + 1);
    const n = Math.floor(owed), until = now + 60;
    let done = 0;
    while (done < n && performance.now() < until) { step(1); done++; if (gol.now() % 8 === 0) lives(); }
    owed = done < n ? 0 : owed - n;
    if (done) calm = 0;
  }
  last = now;
  // The picture settles for a while after the last step, then rests.
  if (calm < 500) { gol.relax(1); draw(); calm++; }
  timer = setTimeout(loop, Math.max(4, 33 - (performance.now() - now)));
}

onmessage = async ({ data }) => {
  await ready;
  // One step after the other in slow motion, for the page Learn.
  if ('slow' in data) {
    // So small a world often dies at once: the first seed that lives on is taken, or the one that lived longest.
    const start = text => { const given = new TextEncoder().encode(text).slice(0, 2048); new Uint8Array(memory.buffer, gol.inbox(), 2048).set(given); return gol.open(given.length, true); };
    const n = start(data.slow);
    if (n < 0) { postMessage({ wrong: words(-n) }); return; }
    const number = words(n), told = JSON.parse(words(gol.settings())), first = +told.is.seed[0];
    if (!told.explained) { postMessage({ wrong: 'This page cannot explain this world yet. It knows neither brains with real numbers nor stakes and births of any size, nor links and deaths that are “custom”. The page World plays it.' }); return; }
    let best = null;
    for (let seed = first; seed < first + 60 && !(best?.steps.length >= data.steps); seed++) {
      const n = start(`${number};${data.small},seed=${seed}`);
      if (n < 0) { postMessage({ wrong: words(-n) }); return; }
      const beats = JSON.parse(words(gol.beats())), steps = [];
      while (steps.length < data.steps) { const s = JSON.parse(words(gol.slow_step())); if (!s) break; steps.push(s); }
      if (!best || steps.length > best.steps.length) best = { address: number, told, beats, steps };
    }
    postMessage({ slow: best });
    return;
  }
  if ('open' in data) {
    clearTimeout(timer);
    const given = new TextEncoder().encode(data.open).slice(0, 2048);
    new Uint8Array(memory.buffer, gol.inbox(), 2048).set(given);
    const n = gol.open(given.length, !!data.flat);
    open = n > 0;
    if (!open) { postMessage({ wrong: words(-n) }); return; }
    postMessage({ opened: words(n), settings: JSON.parse(words(gol.settings())) });
    gol.relax(data.settle ?? 60);
    spent = taken = 0;
    lives();
    calm = 0; owed = 0; last = performance.now();
    loop();
  }
  if (!open) return;
  if ('speed' in data) speed = data.speed;
  if ('playing' in data) { playing = data.playing; last = performance.now(); calm = 0; }
  if ('step' in data) { for (let k = 0; k < data.step; k++) { step(1); if (gol.now() % 8 === 0) lives(); } calm = 0; draw(); }
  if ('jump' in data) { let shown = performance.now(); while (gol.now() < data.jump && gol.still() < 64) { step(Math.min(4, data.jump - gol.now())); if (performance.now() - shown > 1000) { gol.relax(1); draw(); shown = performance.now(); } } lives(); gol.relax(80); calm = 0; draw(); postMessage({ jumped: gol.now() }); }
  if ('read' in data) postMessage({ readings: JSON.parse(words(gol.read_all())), step: gol.now() });
  if ('state' in data) postMessage({ state: words(gol.fingerprint()), step: gol.now() });
  if ('level' in data) {
    const n = gol.level(data.level, !!data.twin), m = gol.links_count();
    const links = new Uint32Array(memory.buffer, gol.links_at(), m * 2).slice();
    const spots = new Float32Array(memory.buffer, gol.spots_at(), n * 3).slice();
    postMessage({ level: data.level, twin: !!data.twin, n, links, spots }, [links.buffer, spots.buffer]);
  }
};
