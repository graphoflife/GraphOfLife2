// The digits of a law in words. The engine settles which laws have a meaning.
export const DIGITS = [
  ['C', 'What is contested?', ['nothing', 'links, by moves', 'links, by stakes', 'places, by stakes']],
  ['D', 'Who wins?', ['the larger stake', 'a lottery', 'the larger, unless a coalition outbids it']],
  ['F', 'Where do lost tokens go?', ['back', 'to the winner', 'to the ground', 'to the neighbours']],
  ['P', 'What else passes along links?', ['nothing', 'tokens', 'signals', 'both']],
  ['B', 'When is a child born?', ['with enough for two', 'by choice', 'after a win']],
  ['H', 'Which links does it get?', ['its parent', 'half of its parent’s', 'one neighbour’s too', 'as many as it has room for']],
  ['X', 'What if an agent dies?', ['neighbours join hands', 'one heir takes its links', 'only the largest piece lives on', 'one heir; who is only a passage goes too']],
  ['L', 'How do links move?', ['never', 'the loser steps on', 'unused ones are cut', 'both']],
  ['K', 'What does a link cost?', ['room for a token', 'a locked token', 'nothing']],
];
export const MINDS = ['one fixed move', 'compares wealth', 'remembers', 'listens', 'small neural net'];
export const GAMES = { 0: 'the simplest', 8: 'rock, paper, scissors' };

export function parse(address) {
  const [law, ...rest] = address.trim().split('-');
  const p = Object.fromEntries(rest.map(x => [x[0], x.slice(1)]));
  return { law, g: +(p.g ?? 8), m: +(p.m ?? 2), u: +(p.u ?? 4), t: +(p.t ?? 4096), s: +(p.s ?? 1), d: +(p.d ?? 0), f: +(p.f ?? 0) };
}
export const text = a => `${a.law}-g${a.g}-m${a.m}-u${a.u}-t${a.t}-s${a.s}${a.d ? `-d${a.d}` : ''}${a.f ? `-f${a.f}` : ''}`;
export const BASELINE = '321213222-g0-m3-u4-t4096-s1';
