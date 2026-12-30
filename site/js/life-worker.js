// Runs the new engine off the page. One worker holds one world. Another one is the clerk of the page: it knows the table, reads numbers
// and draws worlds by chance, so that the open world lives on until the next one is sure.
import { engine } from './life-engine.js';

/** More links than this make a browser slow, and so do longer steps (milliseconds). Then the world waits, and somebody may play on. */
const MANY = 500_000, LONG = 1500;
/** How many phases there are, and one place for what belongs to none. */
const PARTS = 10;
/** So many steps the page Learn keeps. */
const STEPS = 24;
const ready = fetch(new URL('../gol2.wasm', import.meta.url)).then(engine);
let one, open = false, playing = false, speed = 8, owed = 0, last = 0, timer = null, calm = 0, spent = new Float64Array(PARTS), taken = 0, goal = 0, calmFor = 64, warned = false;

function draw() { const d = one.draw(); postMessage({ draw: d }, [d.spots.buffer, d.links.buffer]); }
function lives() {
  const r = one.read(), times = Array.from(spent, x => x / Math.max(1, taken));
  postMessage({ lives: taken ? { ...r, times } : r, step: one.gol.life_now() });
  spent.fill(0); taken = 0;
}
const dead = () => one.gol.life_agents() < 2;
function step() {
  const from = performance.now();
  one.step(spent);
  taken++;
  if (one.gol.life_now() % 8 === 0) lives();
  if (!warned && (one.gol.life_links() > MANY || performance.now() - from > LONG)) { warned = true; playing = false; goal = 0; postMessage({ heavy: { links: one.gol.life_links(), ms: performance.now() - from } }); }
}

let shown = 0;
function loop() {
  const now = performance.now(), until = now + 60;
  if (goal) {
    // Skipping steps: as fast as it goes, with a picture once a second.
    while (goal && one.gol.life_now() < goal && !dead() && one.gol.life_still() < calmFor && performance.now() < until) step();
    if (!goal || one.gol.life_now() >= goal || dead() || one.gol.life_still() >= calmFor) { const reached = goal > 0; goal = 0; one.gol.life_relax(80); lives(); draw(); if (reached) postMessage({ jumped: one.gol.life_now() }); }
    else if (now - shown > 1000) { one.gol.life_relax(1); draw(); shown = now; }
    last = performance.now(); owed = 0; calm = 0;
    timer = setTimeout(loop, 0);
    return;
  }
  if (playing && !dead()) {
    owed = Math.min(owed + (now - last) / 1000 * speed, speed / 4 + 1);
    const n = Math.floor(owed);
    let done = 0;
    while (playing && done < n && !dead() && performance.now() < until) { step(); done++; }
    owed = done < n ? 0 : owed - n;
    if (done) calm = 0;
  }
  last = now;
  // The picture settles for a while after the last step, then rests.
  if (calm < 500) { one.gol.life_relax(1); draw(); calm++; }
  timer = setTimeout(loop, Math.max(4, 33 - (performance.now() - now)));
}

async function hear(data) {
  one = await ready;
  if (data.table) postMessage({ table: one.table() });
  if ('any' in data) { postMessage({ any: one.any(data.any, data.limits, data.luck) }); return; }
  if ('learn' in data) { const l = one.learn(data.learn); postMessage({ learned: { ...l, film: one.film(l.small, STEPS), program: one.text(l.address) }, turn: data.turn }); return; }
  if ('fit' in data) { postMessage({ fitted: one.fit(data.fit), turn: data.turn }); return; }
  if ('open' in data) {
    clearTimeout(timer);
    open = false;
    const { address, told } = one.open(data.open, !!data.flat);
    open = true;
    const program = one.program();
    // Phases may come seldom. Only after two rounds in which nothing happened does a world stand still.
    calmFor = 2 * Math.max(32, ...[...told.order.is.matchAll(/[a-z](\d+)/g)].map(m => +m[1]));
    postMessage({ opened: address, lines: program.split('\n').filter(l => l.trim() && !l.trim().startsWith('#')).length, calmFor });
    one.gol.life_relax(data.settle ?? 60);
    spent.fill(0); taken = 0; calm = 0; owed = 0; goal = 0; warned = false;
    lives();
    last = performance.now();
    loop();
  }
  if (!open) return;
  if ('speed' in data) speed = data.speed;
  if ('playing' in data) { playing = data.playing; if (!playing) goal = 0; last = performance.now(); calm = 0; }
  if ('step' in data) { for (let k = 0; k < data.step && !dead(); k++) step(); lives(); calm = 0; draw(); }
  if ('jump' in data) { goal = data.jump; shown = performance.now(); }
  if ('read' in data) postMessage({ readings: one.all(), step: one.gol.life_now() });
  if ('level' in data) { const l = one.level(data.level, !!data.twin); postMessage(l, [l.links.buffer, l.spots.buffer]); }
  if (data.net) postMessage({ net: one.net() });
  if (data.program) postMessage({ program: one.program() });
}
// One message after the other, and what goes wrong is told in words.
let line = Promise.resolve();
onmessage = ({ data }) => { line = line.then(() => hear(data)).catch(e => postMessage({ wrong: e.message, turn: data.turn })); };
