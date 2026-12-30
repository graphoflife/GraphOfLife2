// A worker that answers questions: `[id, ask, what]` goes there and `[id, answer]` comes back.
export function helper(file, failed) {
  const worker = new Worker(new URL(file, import.meta.url), { type: 'module' }), answers = new Map();
  let calls = 0;
  // After `close` no answer comes any more: whoever waits for one waits for ever, and nothing is drawn on a page that is gone.
  worker.onmessage = ({ data: [id, answer] }) => { const done = answers.get(id); answers.delete(id); done?.(answer); };
  worker.onerror = failed;
  return { ask: (what, about, give = []) => new Promise(done => { answers.set(++calls, done); worker.postMessage([calls, what, about], give); }), close: () => worker.terminate() };
}
