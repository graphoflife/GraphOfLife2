// The front page: the eyes, or a world that is alive right now, behind the title.
import { LiveWorld } from './world.js';

const WORLD = 'grown', KEY = 'gol.home.backdrop';
let stage, canvas, world, active = false, full = false, backdrop = 'eyes', last = 0, loop = 0;

export function init() {
  stage = document.querySelector('.home-stage');
  canvas = document.getElementById('homeCanvas');
  Entrance.init(stage);
  Eyes.init(document.getElementById('homeEyes'), stage, document.getElementById('homeSeal'));
  Tube.init(document.getElementById('homeTube'), stage);
  try { if (localStorage.getItem(KEY) === 'world') backdrop = 'world'; } catch { /* the eyes */ }
  for (const b of document.querySelectorAll('#homeBackdrop button')) b.addEventListener('click', () => choose(b.dataset.backdrop));
  document.getElementById('homeFull').addEventListener('click', enterFull);
  stage.addEventListener('click', e => { if (!e.target.closest('a')) leaveFull(); });
  addEventListener('keydown', e => { if (e.key === 'Escape') leaveFull(); });
  document.addEventListener('fullscreenchange', () => { if (!document.fullscreenElement) leaveFull(); });
  new ResizeObserver(resize).observe(stage);
  addEventListener('themechange', () => { world?.retheme(); if (active) { Entrance.repaint(); Eyes.repaint(); Tube.repaint(); } });
  mark();
}

function mark() {
  const eyes = backdrop === 'eyes';
  stage.classList.toggle('backdrop-eyes', eyes);
  Tube.show(eyes ? Eyes.canvas : canvas, eyes);
  for (const b of document.querySelectorAll('#homeBackdrop button')) b.setAttribute('aria-pressed', String(b.dataset.backdrop === backdrop));
}

function choose(next) {
  if (next === backdrop) return;
  backdrop = next;
  try { localStorage.setItem(KEY, next); } catch { /* kept for the visit */ }
  mark();
  if (next === 'eyes') { world?.close(); Eyes.start(); } else { Eyes.stop(); live(); }
}

function live() {
  try {
    world ||= new LiveWorld(canvas, { engine: './life-worker.js', keep: true, dpr: 1, linkStrength: 2.2, size: 1.8, on: {
      draw: d => Entrance.report({ ids: { length: d.n }, edges: { length: d.links.length / 2 }, tokens: [16384] }) } });
  } catch (error) { console.warn(error.message); return; }
  world.open(WORLD);
  world.tell({ jump: 128 });
  world.tell({ speed: 3, playing: !Entrance.calm });
}

export function setActive(on) {
  if (on === active) return;
  active = on;
  document.getElementById('homeControls').hidden = !on;
  cancelAnimationFrame(loop);
  if (!on) { leaveFull(); Entrance.stop(); Eyes.stop(); world?.close(); return; }
  Tube.resize();
  stage.classList.remove('play');
  void stage.offsetWidth;
  stage.classList.add('play');
  Entrance.start();
  if (backdrop === 'eyes') Eyes.start(); else live();
  last = performance.now();
  const tick = now => {
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    Entrance.tick(dt);
    if (backdrop === 'eyes') Eyes.tick(dt);
    else if (world?.last) { if (!Entrance.calm) world.graph.turn[0] += 0.06 * dt; world.graph.zoom = 1.25; world.graph.draw(); Tube.mark(); }
    Tube.tick();
    loop = requestAnimationFrame(tick);
  };
  loop = requestAnimationFrame(tick);
}

function resize() { if (!active) return; Entrance.resize(); Eyes.resize(); Tube.resize(); }

function enterFull() {
  if (full) return;
  full = true;
  stage.classList.add('is-full');
  const fill = () => stage.classList.add('is-filling');
  if (document.fullscreenEnabled && stage.requestFullscreen) stage.requestFullscreen().catch(fill); else fill();
}
function leaveFull() {
  if (!full) return;
  full = false;
  stage.classList.remove('is-full', 'is-filling');
  if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
}
