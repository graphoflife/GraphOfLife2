// What one step does under a given law: in words, and as a small Python program.
// The engine itself is engine/src/world.rs. This says the same, shorter and slower.

/** The answers by name. */
export function rules(law) {
  const [contest, decide, lost, pass, birth, child, death, move, cost] = [...law].map(Number);
  return { contest, decide, lost, tokens: !!(pass & 1), signals: !!(pass & 2), birth, child, death, steps: !!(move & 1), cuts: !!(move & 2), buys: !!(move & 4), chooses: child === 4 || !!(move & 4), cost, fights: contest > 0 && contest < 4, stakes: contest === 2 || contest === 3, flows: contest === 4 };
}

const WHO = ['the larger stake wins', 'a lottery decides: twice the stake, twice the chance', 'the larger stake wins, unless neighbours who join together have put down more. Then the strongest of them wins'];

/** What stays at home, in thousandths, and what one token there and one from outside count, as the smallest whole numbers. */
function home(w) {
  const many = Math.round(w.weigh * 1000), both = (a, b) => b ? both(b, a % b) : a, d = both(many, 1000);
  return { keep: Math.round(w.keep * 1000), here: many / d, there: 1000 / d };
}

/** Everything a world follows: its law, and the details beside it. Rules that mean nothing here are off. */
function all(w) {
  const r = rules(w.law), grows = w.m === 7 && r.fights, mind = w.m === 7 ? 2 : w.m;
  return [{ ...r, signals: r.signals && w.m !== 7, grows, trades: r.flows ? w.y || 0 : 0, age: w.a || 0, mix: w.b || 0, least: w.c || 0, springs: r.flows ? w.e || 0 : 0, home: r.contest === 3 && (w.keep || w.weigh !== 1) ? home(w) : null, heads: r.contest === 3 && r.decide === 2 ? w.n || 0 : 0,
    caught: r.contest === 1 || r.contest === 2 ? w.i || 0 : 0, living: w.l || 0, veins: r.flows ? w.v || 0 : 0, rare: 2 ** (w.w ?? 5) }, mind];
}

/** The parts of a step, in the order they happen. Each: name in the engine, title, words, code, and what to say it did. */
export function parts(world) {
  const [r, mind] = all(world), { rare } = r, out = [], add = (part, title, say, code) => out.push({ part, title, say, code });
  const knows = ['nothing: it always does the same', 'whether that neighbour is poorer, as rich or richer', 'whether that neighbour is poorer, as rich or richer, and what it did last time',
    'whether that neighbour is poorer, as rich or richer, what it did last time, and the signal it shows', 'the same things as a listener, but a small neural net makes the answers', 'the same things as a listener, but a large neural net makes the answers',
    'the same things as a listener, and also how many tokens and links both of them have and what it did itself last time. A large neural net makes the answers'][mind];

  add('look', 'Look', [
    r.signals ? 'First everybody shows a signal, 0, 1 or 2. It costs nothing and means nothing by itself.' : '',
    r.fights ? `Every agent looks at each neighbour and settles what to do to it${r.stakes ? ': stake nothing (0), a little (1) or a lot (2)' : ': one move of the game'}.` : `${r.flows ? 'Nobody fights' : 'Nothing is contested'} in this law, so there is nothing to decide about a neighbour.`,
    r.grows ? 'Its mind is a list of rules. A rule says: if that neighbour is so rich, did this last time, and looks like that, do this. The first rule that fits decides. If none fits, the answer is 0.' : '',
    r.grows ? 'How somebody looks is its own list of rules, written as zeros and ones. A rule can ask for a short pattern in it. An agent uses, and shows, only as many of its first rules as it has tokens.' : '',
    r.fights ? `${r.grows ? '' : `Its mind knows ${knows}. `}All look at the same moment, before anything changes.` : '',
  ], lookCode(r, mind));

  if (r.contest === 1) add('settle', 'Play the game', [
    'Each link is one round of a small game, like rock, paper, scissors. Both sides have chosen their move, and the table of the game says who wins.',
    `The loser owes one token. ${['', 'It goes to the winner.', 'It falls to the ground at the loser’s place.', 'It goes to a neighbour of the loser.'][r.lost]} Who owes more than it has pays what it has.`], GAME[r.lost]);
  if (r.stakes) add('stake', 'Put down stakes', [
    `This is a Blotto game: everybody puts down ${r.cost === 1 ? 'all tokens that are not locked in links' : 'all its tokens'} at once, without seeing what the others do.`,
    r.contest === 3 ? 'They go on its own place and on the places of neighbours: evenly on all it marked 2. If it marked none 2, on those marked 1. If none at all, on its own place.' : 'They go on its links and its own place: evenly on all it marked 2. If it marked none 2, on those marked 1. If none at all, on its own place.',
    r.home?.keep ? `${r.home.keep / 10} of 100 tokens, rounded up, stay at home before the rest is put down.` : '',
    r.contest === 3 ? 'What stays at home defends its own place.' : 'What stays at home is safe.'], stakeCode(r));
  if (r.contest === 2) add('settle', 'Settle the links', [
    `On each link the two stakes meet, and ${WHO[r.decide]}. Equal stakes: ${r.decide === 1 ? 'chance decides' : 'nothing happens'}.`,
    ['All stakes go back. The loser then pays the winner one token.', 'The loser’s stake goes to the winner.', 'The loser’s stake falls to the ground at its place.', 'The loser’s stake is spread over the loser’s neighbours.'][r.lost]], linkCode(r));
  if (r.contest === 3) add('settle', 'Settle the places', [
    `On each place the stakes are compared, and ${r.heads ? 'the largest stake wins, unless two or more others have joined. Then the largest of those who joined wins, however little they stake: heads count, not tokens' : WHO[r.decide]}.${r.home && r.home.here !== r.home.there ? ` ${r.home.there === 1 ? `A token at home counts ${r.home.here} times` : `${r.home.there} tokens at home count as much as ${r.home.here} from outside`}.` : ''}`,
    'If a neighbour wins, a copy of its mind moves in. The place and its links stay. This is how minds that win spread.',
    ['Stakes that lost go back to who put them down.', 'All stakes stay on the place, so they belong to its new mind.', 'Stakes that lost fall to the ground there.', 'Stakes that lost are spread over the neighbours of the place.'][r.lost]], placeCode(r));
  if (r.flows) {
    add('gather', 'Eat, or dam', ['What lies on the ground is food. Everybody eats one token of the food at its own place.', r.trades ? 'There are two trades and two kinds of food, and each trade can eat only one kind.' : '', 'Or it dams its place: then it eats nothing in this step, and no food runs away from there. Its mind decides this by how many tokens it has for its links.'], eatCode(r));
    add('flow', 'Food runs downhill', [r.veins ? 'Each place with food and without a dam feeds all neighbours that have less, the lowest first. A link carries as many tokens as it is wide, but at most half of the difference. All look at the same moment, before the first token moves.' : 'Each place with food and without a dam passes one token of it to the neighbour with the least food, if that one has less. All look at the same moment, before the first token moves.',
      r.veins ? `Links are like veins. One that was full grows wider by one. One that was not grows narrower by one, with a chance of 1 in ${rare}. A new link is one wide.` : '', r.trades ? 'Each kind of food runs by itself.' : ''], flowCode(r));
    add('wear', 'Tokens wear off', [`Each token that an agent holds falls off with a chance of 1 in ${rare}, and is food from then on.`, r.trades ? 'It is food only for the other trade. So each trade lives on what the other one loses, and neither can live alone.' : '', r.springs ? `It comes up again at ${r.springs === 1 ? 'one place, the spring' : `${r.springs} places, the springs`}, wherever it wore off. If the agent on a spring dies, its richest neighbour gets the spring.` : r.lost === 3 ? 'It falls at a neighbour’s place: the first at the one with the least food, the next at the one with the second least, and so on. So nobody gets its own loss, and everybody lives on what the neighbours lose.' : 'It falls to the ground at the agent’s own place.'], wearCode(r, rare));
  }
  if (r.fights && r.lost === 2) add('gather', 'Gather', ['Whoever has tokens on the ground at its place picks up one.'], `
def gather():
    for a in near:
        if ground[a]:
            ground[a] -= 1
            tokens[a] += 1`);
  if (r.caught) add('catch', 'Catch a mind', [`Who lost takes over a copy of the mind it lost most to, with a chance of 1 in ${2 ** r.caught}. So a mind that wins spreads like an infection, and nobody has to die for it.`], `
def catch():
    caught = {a: copy(mind[worst[a][1]]) for a in near if a in worst and random.random() < 1 / ${2 ** r.caught}}
    mind.update(caught)`);
  if (r.living) add('change', 'Minds change', [`The mind of a living agent changes in one point, with a chance of 1 in ${2 ** r.living}.`], `
def change():
    for a in near:
        if random.random() < 1 / ${2 ** r.living}:
            mind[a] = copy(mind[a], 1)`);
  if (r.tokens) add('pass', 'Pass a token on', ['Everybody with two tokens or more gives one to its poorest neighbour, if that makes the two more equal.'], `
def pass_on():
    before = dict(tokens)
    for a in near:
        poorest = min(shuffled(near[a]), key=before.get, default=None)
        if poorest is not None and before[a] >= 2 and before[poorest] + 2 <= before[a]:
            tokens[a] -= 1
            tokens[poorest] += 1
            used.add(link(a, poorest))`);
  add('breed', 'Have a child', [
    ['An agent has a child as soon as it could put two tokens on each of its links and on its own place. The child gets half of its tokens.', 'The mind decides: no child, a child with one token, or a child with half of all tokens.', 'Who holds more than at the start of the step has a child, and gives it half of what it won.'][r.birth],
    `The child is linked to its parent${['.', ', and each of the parent’s other links is handed over to it with a chance of one half, as far as it has tokens for them.', ' and to one of the parent’s neighbours.', ' and to as many of the parent’s neighbours as it has tokens for.', '. The parent’s mind says yes or no to each of its neighbours, and the child is linked to those with a yes, as far as it has tokens for them.'][r.child]}`,
    r.least ? `A child is born with at least ${r.least} tokens. Who has no more than that has no child.` : '',
    r.mix ? `Its mind is mixed from two: each answer comes from its parent or from ${r.mix === 1 ? 'one of the parent’s neighbours, picked by chance' : 'the parent’s richest neighbour'}. Now and then there is one mistake in it.` : `It gets a copy of the parent’s mind. Now and then a copy has one mistake in it.${r.living ? '' : ' That is the only way something new comes in.'}`, !r.trades ? '' : r.trades > 62 ? 'It has the trade of its parent.' : `It has the trade of its parent, but once in ${2 ** r.trades} births the other one.`], breedCode(r) + (r.child === 4 ? wantsCode(r, mind) : ''));
  if (r.steps) add('step', 'Move a link', [r.fights ? 'Who lost lets go of the neighbour it lost most to, and links to one of that neighbour’s neighbours instead.' : 'Everybody lets go of one neighbour, picked by chance, and links to one of that neighbour’s neighbours instead.'], stepCode(r));
  if (r.buys) add('buy', 'Buy a link', [`Everybody meets one neighbour of a neighbour, by chance, if it has a token to spare${r.cost === 2 ? '' : ' and room for one more link'}. Its mind sees ${['nothing about this stranger', 'whether the stranger is poorer, as rich or richer'][Math.min(mind, 1)]}${mind >= 3 && r.signals ? ', and its signal' : ''}${mind === 6 ? ', and the tokens and links of both' : ''}, and says yes or no.`,
    'After a yes it pays the stranger one token, and the two are linked. The token is the room the stranger needs for the link.'], buyCode(r) + (r.child === 4 ? '' : wantsCode(r, mind)));
  if (r.cuts) add('cut', 'Cut unused links', [`${r.flows ? 'A link that no token passed in this step is cut with a chance of 1 in ' + rare : `Links that no token ${r.contest === 1 ? 'was owed over' : 'passed'} in this step are cut`}${r.death === 2 ? '. Pieces may break off.' : ', but only where the two ends stay joined through a common neighbour. So the network never falls apart.'}`], `
def cut_unused():
    for a, b in shuffled(links()):
        if link(a, b) not in used${r.death === 2 ? '' : ' and near[a] & near[b]'}${r.flows ? ` and random.random() < 1 / ${rare}` : ''}:
            part(a, b)`);
  if (r.age) add('age', 'Grow old', [`Every agent dies with a chance of 1 in ${2 ** r.age}, however rich it is. Its neighbours share its tokens.`], `
def grow_old():
    inherited = dict.fromkeys(near, 0)
    for a in near:
        if near[a] and random.random() < 1 / ${2 ** r.age}:
            heirs = shuffled(near[a])
            for k in range(tokens[a]${r.flows ? '' : ' + ground[a]'}):
                inherited[heirs[k % len(heirs)]] += 1
            tokens[a] = 0${r.flows ? '' : '\n            ground[a] = 0'}
    for a, n in inherited.items():
        tokens[a] += n`);
  add('bury', 'Bury the dead', ['Who has no token left dies.', r.flows ? 'The food at its place goes to its richest neighbour.' : '', ['Its neighbours join hands: each is linked to the next, so the network stays whole.', 'Its richest neighbour is the heir and takes over its links.', 'Its links vanish with it.', 'Its richest neighbour is the heir and takes over its links.'][r.death]], buryCode(r));
  if (r.cost !== 2) add('room', 'Make room', [
    `Every link needs one token at each end${r.cost === 1 ? ', and that token is locked there: it cannot be staked' : ''}. Who has more links than tokens must lose some.`,
    r.death === 2 ? 'Chance picks which ones are cut. Pieces may break off.' : 'It cuts links whose two ends share a neighbour. If that is not enough, it hands links to the neighbour with the most room.'], roomCode(r));
  if (r.death === 2) add('drop', 'Keep the largest piece', ['If the network has fallen apart, only the largest piece lives on. The tokens of all others fall on the survivors, by chance.', 'This is the one rule that is not local: no agent could know which piece is the largest.'], `
def drop():
    rest = set(near)
    pieces = []
    while rest:
        piece, look_at = set(), [rest.pop()]
        while look_at:
            a = look_at.pop()
            piece.add(a)
            look_at += near[a] - piece
        rest -= piece
        pieces.append(piece)
    pieces.sort(key=len, reverse=True)
    for a in [a for piece in pieces[1:] for a in piece]:
        fallen = tokens[a] + ${r.trades ? 'food[0][a] + food[1][a]' : 'ground[a]'}
        remove(a)
        for _ in range(fallen):
            tokens[random.choice(sorted(pieces[0]))] += 1`);
  if (r.death === 3) add('drop', 'Take in who holds nothing', ['Who only passes between two agents that are not linked, and is poorer than both, goes (between equals, chance decides). The two are linked instead and share its tokens.', 'Who hangs on a single link is taken in by that neighbour.'], `
def drop():
    wealth = {a: (tokens[a], random.random()) for a in near}   # chance decides between equals
    going = [a for a in near if len(near[a]) == 2 and wealth[a] < min(wealth[b] for b in near[a])]
    for a in shuffled(going):
        if len(near[a]) == 2:
            b, c = shuffled(near[a])
            if c not in near[b]:
                everything = tokens[a] + ${r.trades ? 'food[0][a] + food[1][a]' : 'ground[a]'}
                remove(a)
                join(b, c)
                tokens[b] += everything // 2
                tokens[c] += everything - everything // 2
    for a in shuffled(a for a in near if len(near[a]) == 1):
        if len(near[a]) == 1:
            b, = near[a]
            tokens[b] += tokens[a]
            ${r.trades ? 'for ground in food:\n                ' : ''}ground[b] += ground[a]
            remove(a)`);
  for (const p of out) { p.say = p.say.filter(Boolean); p.code = p.code.trim(); }
  return out;
}

const mark = (r, mind) => ['"to",', '"to", richer(a, b)', '"to", richer(a, b), before.get((b, a), 0)'][Math.min(mind, 2)] + (mind >= 3 && r.signals ? ', signal[b]' : '') + (mind === 6 ? ',\n                before.get((a, b), 0), *(size(n) for n in (tokens[a], len(near[a]), tokens[b], len(near[b])))' : '');
function lookCode(r, mind) {
  const shows = r.signals ? `
    ${r.chooses ? 'signal.clear()\n    signal.update({a: mind[a]["show", means(a)] for a in near})' : 'signal = {a: mind[a]["show", means(a)] for a in near}'}` : '';
  return `
def look():
    before = dict(did)${shows}
    did.clear()
    used.clear()${r.grows ? `
    shown = {a: looks(a) for a in near}
    for a in near:
        for b in near[a]:
            did[a, b] = decide(a, b, before.get((b, a), 0), shown[b])

def looks(a):
    """The rules it has the tokens for, as zeros and ones."""
    return "".join(f"{deed:02b}{rich:02b}{last:03b}{pattern}" for rich, last, pattern, deed in mind[a]["rules"][:tokens[a]])

def decide(a, b, deed_of_b, look_of_b):
    for rich, last, pattern, deed in mind[a]["rules"][:tokens[a]]:       # 0: any wealth, any last deed
        if rich in (0, richer(a, b) + 1) and last in (0, deed_of_b + 1) and pattern in look_of_b:
            return deed
    return 0` : r.fights ? `
    for a in near:
        for b in near[a]:
            did[a, b] = ${mind === 6 ? 'answer(a, ' : 'mind[a]['}${mark(r, mind)}${mind === 6 ? ')' : ']'}` : ''}${mind === 6 && (r.fights || r.chooses) ? `

def size(n):                                 # 0 or 1, then 2, 4, 8, and 16 or more
    return min(4, max(1, n).bit_length() - 1)

def answer(a, *situation):                   # far too many to list: drawn when first met
    return mind[a].setdefault(situation, random.randrange(ANSWERS[situation[0]]))` : ''}`;
}
const eatCode = r => `
dams = set()

def gather():
    dams.clear()
    for a in near:
        if mind[a]["home", means(a)] == 2:
            dams.add(a)
        elif ${r.trades ? 'food[trade[a]]' : 'ground'}[a]:
            ${r.trades ? 'food[trade[a]]' : 'ground'}[a] -= 1
            tokens[a] += 1`;
const flowCode = r => r.veins ? `
width = {}                                   # how many tokens a link carries; 1 if it is not named here

def flow():
    full = set()${r.trades ? '\n    for ground in food:                   # each kind by itself\n        run(ground, full)' : '\n    run(ground, full)'}
    for l in links():
        if l in full:
            width[l] = width.get(l, 1) + 1
        elif width.get(l, 1) > 1 and random.random() < 1 / ${r.rare}:
            width[l] -= 1

def run(ground, full):
    runs = []
    for a in near:
        left = 0 if a in dams else ground[a]
        for b in sorted(shuffled(near[a]), key=ground.get):
            n = min(width.get(link(a, b), 1), (ground[a] - ground[b] + 1) // 2, left)
            if n <= 0:
                break
            left -= n
            runs.append((a, b, n))
    for a, b, n in runs:
        ground[a] -= n
        ground[b] += n
        used.add(link(a, b))
        if n == width.get(link(a, b), 1):
            full.add(link(a, b))` : `
def flow():${r.trades ? '\n    for ground in food:                   # each kind by itself\n        run(ground)\n\ndef run(ground):' : ''}
    runs = []
    for a in near:
        if ground[a] and a not in dams:
            lowest = min(shuffled(near[a]), key=ground.get, default=a)
            if ground[lowest] < ground[a]:
                runs.append((a, lowest))
    for a, b in runs:
        ground[a] -= 1
        ground[b] += 1
        used.add(link(a, b))`;
const wearCode = (r, rare) => r.springs ? `
def wear():
    fallen = []
    for a in near:
        n = sum(random.random() < 1 / ${rare} for _ in range(tokens[a]))
        tokens[a] -= n
        fallen += [${r.trades ? 'food[1 - trade[a]]' : 'ground'}] * n${r.trades ? '       # only the other trade can eat it' : ''}
    first = random.randrange(len(springs))
    for k, kind in enumerate(fallen):
        kind[springs[(first + k) % len(springs)]] += 1` : `
def wear():
    falls_at = []
    for a in near:
        fallen = sum(random.random() < 1 / ${rare} for _ in range(tokens[a]))
        tokens[a] -= fallen${r.trades ? '\n        ground = food[1 - trade[a]]       # only the other trade can eat it' : ''}
        ${r.lost === 3 ? `around = sorted(shuffled(near[a]), key=ground.get) or [a]
        for k in range(fallen):
            b = around[k % len(around)]
            falls_at.append(${r.trades ? '(ground, b)' : 'b'})
            used.add(link(a, b))` : `falls_at += [${r.trades ? '(ground, a)' : 'a'}] * fallen`}
    for ${r.trades ? 'ground, a' : 'a'} in falls_at:
        ground[a] += 1`;
const TO = {
  1: 'gain[b] += n', 2: 'ground[a] += n', 3: 'spread(a, n)',
};
const SPREAD = `
def spread(a, n):
    """Hands n tokens round the neighbours of a."""
    around = shuffled(near[a]) or [a]
    for k in range(n):
        gain[around[k % len(around)]] += 1`;
const PAY = lost => `
def pay(a, b, n):
    """a lost n tokens to b."""
    tokens[a] -= n
    ${TO[lost]}`;
const LOST = `
    if n > worst.get(a, (0, None))[0]:
        worst[a] = (n, b)`;
const GAME = [1, 1, 2, 3].map(lost => `${lost === 3 ? SPREAD + '\n' : ''}${PAY(lost)}

def settle():
    debts = {a: [] for a in near}
    for a, b in links():
        wins = BEATS[did[a, b]][did[b, a]]
        if wins:
            winner, loser = (a, b) if wins > 0 else (b, a)
            debts[loser].append(winner)
            used.add(link(a, b))
    for a, winners in debts.items():
        for b in shuffled(winners)[:tokens[a]]:
            pay(a, b, 1)
        if winners:
            worst[a] = (1, random.choice(winners))`);
const stakeCode = r => `
def stake():
    for a in near:
        stakes[a] = {}
    for a in near:
        budget = ${r.cost === 1 ? 'max(0, tokens[a] - len(near[a]))' : 'tokens[a]'}
        marks = {b: did[a, b] for b in near[a]}
        marks[a] = mind[a]["home", means(a)]
        most = 2 if 2 in marks.values() else 1
        targets = shuffled(b for b in marks if marks[b] == most) or [a]
        tokens[a] -= budget${r.home?.keep ? `
        kept = (${r.home.keep} * budget + 999) // 1000        # rounded up, stays at home
        if kept:
            stakes[a][a] = kept` : ''}
        for k in range(budget${r.home?.keep ? ' - kept' : ''}):
            b = targets[k % len(targets)]
            stakes[b][a] = stakes[b].get(a, 0) + 1
            used.add(link(a, b))`;
const linkCode = r => `${r.lost === 3 ? SPREAD + '\n' : ''}${PAY(r.lost || 1)}${LOST}

def settle():
    for a in near:                        # all stakes return, then the losers pay
        for b, n in stakes[a].items():
            tokens[b] += n
    owes = []
    for a, b in links():
        x, y = stakes[b].get(a, 0), stakes[a].get(b, 0)${r.decide === 1 ? `
        if x == y == 0:
            continue
        a_wins = random.random() * (x + y) < x` : `
        if x == y:
            continue
        a_wins = x > y`}
        winner, loser, n = (a, b, y) if a_wins else (b, a, x)
        owes.append((loser, winner, ${r.lost === 0 ? '1' : 'n'}))
    for loser, winner, n in shuffled(owes):
        pay(loser, winner, min(n, tokens[loser]))`;
const placeCode = r => `${r.lost === 3 ? SPREAD + '\n' : ''}
def winner_of(place, bids):${r.decide === 1 ? `
    return random.choices(list(bids), bids.values())[0]` : `
    best = max(shuffled(bids), key=bids.get)${r.decide === 2 ? `
    joined = [b for b in shuffled(bids) if b != place and mind[b]["join", rank[b, place]] == 1]
    if ${r.heads ? 'len(joined) > 1' : 'sum(bids[b] for b in joined) > bids[best]'}:
        best = max(joined, key=bids.get)` : ''}
    return best`}

def settle():
    moving = {}
    for place in near:
        bids = stakes[place]
        if not bids:
            continue
        winner = winner_of(place, ${r.home && r.home.here !== r.home.there ? `{b: n * (${r.home.here} if b == place else ${r.home.there}) for b, n in bids.items()}` : 'bids'})
        for b, n in bids.items():
            ${r.lost === 1 ? 'gain[place] += n' : `if b == winner:
                gain[place] += n
            else:
                ${['gain[b] += n', '', 'ground[place] += n', 'spread(place, n)'][r.lost]}`}
            if b != winner and b != place and n > worst.get(b, (0, None))[0]:
                worst[b] = (n, place)
        if winner != place:
            moving[place] = copy(mind[winner])
    mind.update(moving)
    for place in moving:
        worst.pop(place, None)`;
const breedCode = r => `
def breed():
    plans = []
    for a in shuffled(near):
        t = tokens[a]
        ${['half = t // 2 if means(a) == 2 else 0', 'half = (0, 1, t // 2)[mind[a]["child", means(a)]]', 'half = min((t - start[a] + 1) // 2, t - 1) if t > start[a] else 0'][r.birth]}${r.least ? `
        half = max(half, ${r.least}) if half and t > ${r.least} else 0` : ''}
        if t >= 2 and half > 0${r.cost === 2 ? '' : ' and len(near[a]) + 1 <= t - half'}:
            plans.append((a, half))
    for a, half in plans:
        others = shuffled(near[a])
        ${r.child === 4 ? 'friends = [b for b in others if has_room(b) and wants(a, "friend", b)]\n        ' : ''}${r.mix ? `other = ${r.mix === 1 ? 'random.choice(others)' : 'max(others, key=tokens.get)'} if others else a
        ` : ''}child = new_agent(half, copy(${r.mix ? 'mixed(mind[a], mind[other])' : 'mind[a]'}))
        ${r.trades ? `trade[child] = ${r.trades > 62 ? 'trade[a]' : `trade[a] ^ (random.random() < 1 / ${2 ** r.trades})`}
        ` : ''}tokens[a] -= half
        join(a, child)${['', `
        handed = [b for b in others if random.random() < 0.5]
        for b in handed[:half - 1]:
            part(a, b)
            join(child, b)`, `
        for b in [b for b in others if has_room(b)][:min(1, half - 1)]:
            join(child, b)`, `
        for b in [b for b in others if has_room(b)][:half - 1]:
            join(child, b)`, `
        for b in friends[:half - 1]:
            join(child, b)`][r.child]}`;
const wantsCode = (r, mind) => `

def wants(a, what, b):
    """Whether the mind of a says yes to a link with b."""
    return ${mind === 6 ? 'answer(a, ' : 'mind[a]['}${asks(r, mind)}${mind === 6 ? ')' : ']'} == 1`;
const asks = (r, mind) => ['what,', 'what, richer(a, b)', 'what, richer(a, b), did.get((b, a), 0)'][Math.min(mind, 2)] + (mind >= 3 && r.signals ? ', signal.get(b, 0)' : '')
  + (mind === 6 ? ',\n                  did.get((a, b), 0), *(size(n) for n in (tokens[a], len(near[a]), tokens[b], len(near[b])))' : '');
const buyCode = r => `
def buy():
    plans = []
    for a in near:
        if near[a] and tokens[a] >= ${r.cost === 2 ? '2' : 'len(near[a]) + 2'}:
            b = random.choice(list(near[random.choice(list(near[a]))]))
            if b != a and b not in near[a] and tokens[b] > 0 and wants(a, "buy", b):
                plans.append((a, b))
    for a, b in shuffled(plans):
        if b not in near[a]:
            tokens[a] -= 1
            tokens[b] += 1
            join(a, b)`;
const stepCode = r => `
def step():
    for a in shuffled(near):
        ${r.fights ? `b = worst.get(a, (0, None))[1]
        if b not in near[a]:
            continue` : `if not near[a]:
            continue
        b = random.choice(list(near[a]))`}
        c = random.choice(list(near[b]))
        if c != a and c not in near[a] and has_room(c):
            part(a, b)
            join(a, c)`;
const buryCode = r => `
def bury():
    for a in shuffled(a for a in near if tokens[a] == ${r.flows ? '0' : 'ground[a] == 0'}):
        ${r.trades ? `for ground in food:
            if near[a]:
                ground[max(shuffled(near[a]), key=tokens.get)] += ground[a]
                ground[a] = 0
        if food[0][a] or food[1][a]:      # nobody is left to take the food
            continue
        ` : r.flows ? `if near[a] and ground[a]:
            ground[max(shuffled(near[a]), key=tokens.get)] += ground[a]
            ground[a] = 0
        if ground[a]:                     # nobody is left to take the food
            continue
        ` : ''}${r.death === 2 ? 'remove(a)' : 'around = shuffled(near[a])\n        remove(a)'}${r.death === 0 ? `
        for b, c in zip(around, around[1:]):
            join(b, c)` : r.death === 2 ? '' : `
        if around:
            heir = max(around, key=tokens.get)
            for b in around:
                join(heir, b)`}`;
const roomCode = r => `
def make_room():
    for a in shuffled(near):
        for b in shuffled(near[a]):
            if len(near[a]) > tokens[a]${r.death === 2 ? '' : ' and near[a] & near[b]'}:
                part(a, b)${r.death === 2 ? '' : `
        while len(near[a]) > max(1, tokens[a]):
            most = max(near[a], key=lambda b: tokens[b] - len(near[b]))
            if not has_room(most):
                break
            b = next(b for b in near[a] if b != most)
            part(a, b)
            join(most, b)`}`;

/** The whole program for one world. */
export function program(world, beats) {
  const [r, mind] = all(world), steps = parts(world), kinds = r.contest === 1 ? beats.length : 3;
  const questions = [];
  if (r.fights && mind < 6 && !r.grows) questions.push([
    `    ("to",): ${kinds},`,
    `    **{("to", rich): ${kinds} for rich in range(3)},`,
    `    **{("to", rich, last): ${kinds} for rich in range(3) for last in range(${kinds})},`,
    r.signals ? `    **{("to", rich, last, shown): ${kinds} for rich in range(3) for last in range(${kinds}) for shown in range(3)},` : `    **{("to", rich, last): ${kinds} for rich in range(3) for last in range(${kinds})},`][Math.min(world.m, 3)]);
  // Yes or no to a link, from the same things a mind knows when it fights.
  const asked = [r.child === 4 && 'friend', r.buys && 'buy'].filter(Boolean), last = r.fights ? kinds : 1;
  if (mind < 6) for (const name of asked) questions.push([
    `    ("${name}",): 2,`,
    `    **{("${name}", rich): 2 for rich in range(3)},`,
    `    **{("${name}", rich, last): 2 for rich in range(3) for last in range(${last})},`,
    r.signals ? `    **{("${name}", rich, last, shown): 2 for rich in range(3) for last in range(${last}) for shown in range(3)},` : `    **{("${name}", rich, last): 2 for rich in range(3) for last in range(${last})},`][Math.min(world.m, 3)]);
  const wide = mind === 6 && (r.fights || r.chooses);
  const nearest = world.q >= 4 ? world.q & ~1 : 0; // links of a founder, beside the usual ring
  const per = name => questions.push(`    **{("${name}", means): 3 for means in range(3)},`);
  if (r.stakes || r.flows) per('home');
  if (r.birth === 1) per('child');
  if (r.signals) per('show');
  if (r.contest === 3 && r.decide === 2) questions.push('    **{("join", rich): 3 for rich in range(3)},');
  const names = { look: 'look', stake: 'stake', settle: 'settle', gather: 'gather', flow: 'flow', wear: 'wear', catch: 'catch', change: 'change', age: 'grow_old', pass: 'pass_on', breed: 'breed', step: 'step', buy: 'buy', cut: 'cut_unused', bury: 'bury', room: 'make_room', drop: 'drop' };
  const calls = [];
  for (const p of steps) {
    calls.push(`        ${names[p.part]}()`);
    if (p.part === 'settle') calls.push('        for a in near:\n            tokens[a] += gain[a]');
  }
  return `# One world of the Graph of Life: ${world.number}.
# The same rules as the real engine, written short. Chance falls differently here,
# so it grows another world of the same kind.
import random

TOKENS, AGENTS, STEPS = 1000, 250, 200
MISTAKE = ${world.u >= 63 ? '0' : `1 / ${2 ** world.u}`}                       # the chance of a mistake in a copied mind
${r.contest === 1 ? `BEATS = ${JSON.stringify(beats)}   # 1: the row beats the column\n` : ''}
# A mind is a list of answers, one for each situation it can be in.${r.grows ? `
# What to do to a neighbour is a list of rules instead. It can grow.` : ''}
${wide ? `ANSWERS = {"to": ${kinds}, "friend": 2, "buy": 2}\n` : ''}QUESTIONS = {
${questions.join('\n')}
}
near, tokens, ground, mind = {}, {}, {}, {}
${r.trades ? 'food, trade = ({}, {}), {}                # what each of the two trades eats, and who has which\n' : ''}${r.chooses && r.signals ? 'signal = {}\n' : ''}${r.springs ? 'springs = []                              # the agents on whose places springs come up\n' : ''}did, stakes, used, worst, gain, start, rank = {}, {}, set(), {}, {}, {}, {}

def shuffled(things):
    things = list(things)
    random.shuffle(things)
    return things

def link(a, b):
    return min(a, b), max(a, b)

def links():
    return [(a, b) for a in near for b in near[a] if a < b]

def join(a, b):
    if a != b:
        near[a].add(b)
        near[b].add(a)
        did.setdefault((a, b), 0)
        did.setdefault((b, a), 0)
        used.add(link(a, b))

def part(a, b):
    near[a].discard(b)
    near[b].discard(a)${r.veins ? '\n    width.pop(link(a, b), None)' : ''}

def new_agent(amount, its_mind):
    a = new_agent.next = getattr(new_agent, "next", 0) + 1
    near[a], tokens[a], ground[a], mind[a], gain[a] = set(), amount, 0, its_mind, 0
${r.trades ? '    food[0][a], food[1][a], trade[a] = 0, 0, a % 2\n' : ''}    return a

def remove(a):${r.springs ? `
    heirs = shuffled(near[a]) or [b for b in near if b != a]
    if a in springs and heirs:
        springs[:] = [max(heirs, key=tokens.get) if s == a else s for s in springs]` : ''}
    for b in list(near[a]):
        part(a, b)
    del near[a], tokens[a], ground[a], mind[a]${r.trades ? ', food[0][a], food[1][a], trade[a]' : ''}

${r.grows ? `def new_rule():
    """If b is so rich, did this last and shows this pattern: do this."""
    pattern = "".join(random.choice("01") for _ in range(random.randrange(3)))
    return random.randrange(4), random.randrange(${kinds + 1}), pattern, random.randrange(${kinds})

def changed(rules):
    """A rule more, a rule less, or another word in one of them."""
    rules, what = list(rules), random.randrange(6)
    at = random.randrange(len(rules)) if rules else None
    if what == 0 and len(rules) < 32:
        again = rules and random.random() < 0.5
        rules.insert(random.randrange(len(rules) + 1), rules[at] if again else new_rule())
    elif what == 1 and rules:
        rules.pop(at)
    elif what > 1 and rules:
        rich, last, pattern, deed = rules[at]
        if what == 2:
            deed = (deed + random.randrange(1, ${kinds})) % ${kinds}
        elif what == 3:
            rich = (rich + random.randrange(1, 4)) % 4
        elif what == 4:
            last = (last + random.randrange(1, ${kinds + 1})) % ${kinds + 1}
        elif random.random() < 1 / 3:
            pattern = (pattern + random.choice("01"))[:6]
        elif random.random() < 1 / 2:
            pattern = pattern[:-1]
        elif pattern:
            k = random.randrange(len(pattern))
            pattern = pattern[:k] + "10"[int(pattern[k])] + pattern[k + 1:]
        rules[at] = rich, last, pattern, deed
    return rules

` : ''}${r.mix ? `def mixed(mine, theirs):
    m = {q: random.choice((mine, theirs)).get(q, mine[q]) for q in mine}${r.grows ? `
    first, rest = shuffled((mine["rules"], theirs["rules"]))
    cut = random.randint(0, min(len(first), len(rest)))
    m["rules"] = first[:cut] + rest[cut:]` : ''}
    return m

` : ''}def copy(m, chance=MISTAKE):
    m = dict(m)
${r.grows ? `    if random.random() < chance / 2:
        m["rules"] = changed(m["rules"])
` : ''}${r.chooses ? `    links = ("friend", "buy")                    # these answers change on their own
    for part in ([q for q in m if ${r.grows ? 'q != "rules" and ' : ''}q[0] not in links], *([q for q in m if q[0] == x] for x in links)):
        if part and random.random() < chance:
            q = random.choice(part)
            ${wide ? 'n = QUESTIONS.get(q) or ANSWERS[q[0]]\n            m[q] = (m[q] + random.randrange(1, n)) % n' : 'm[q] = (m[q] + random.randrange(1, QUESTIONS[q])) % QUESTIONS[q]'}` : `    ${r.grows ? 'rest = [q for q in m if q != "rules"]\n    if rest and random.random() < chance' : 'if m and random.random() < chance'}:
        q = random.choice(${r.grows ? 'rest' : 'list(m)'})
        ${wide ? 'n = QUESTIONS.get(q) or ANSWERS[q[0]]\n        m[q] = (m[q] + random.randrange(1, n)) % n' : 'm[q] = (m[q] + random.randrange(1, QUESTIONS[q])) % QUESTIONS[q]'}`}
    return m

def means(a):
    """0: too few tokens for its links and its place. 1: one for each. 2: two for each."""
    places = len(near[a]) + 1
    return (tokens[a] >= places) + (tokens[a] >= 2 * places)

def richer(a, b):
    """0: b is poorer than a. 1: as rich. 2: richer."""
    return (tokens[b] >= tokens[a]) + (tokens[b] > tokens[a])

def has_room(a):
    return ${r.cost === 2 ? 'True' : 'len(near[a]) < tokens[a]'}

${steps.map(p => p.code).join('\n\n')}

def play():
    for k in range(AGENTS):               # everybody starts on a ring${nearest ? `, linked to its ${nearest} nearest` : ''}
        new_agent(TOKENS // AGENTS + (k < TOKENS % AGENTS), {q: random.randrange(n) for q, n in QUESTIONS.items()}${r.grows ? ' | {"rules": [new_rule(), new_rule()]}' : ''})
    ring = list(near)
    for a, b in zip(ring, ring[1:] + ring[:1]):
        join(a, b)${nearest ? `
    for far in range(2, ${nearest / 2 + 1}):
        for a, b in zip(ring, ring[far:] + ring[:far]):
            join(a, b)` : ''}${nearest && world.p ? `
    for far in range(1, ${nearest / 2 + 1}):               # ${world.p} of 100 links lead to somebody drawn by chance instead
        for a, b in zip(ring, ring[far:] + ring[:far]):
            strangers = [c for c in ring if c != a and c not in near[a] and has_room(c)]
            if b in near[a] and random.randrange(100) < ${world.p} and strangers:
                part(a, b)
                join(a, random.choice(strangers))` : ''}${r.springs ? `
    springs.extend(ring[k * AGENTS // ${r.springs}] for k in range(${r.springs}))` : ''}
    for now in range(1, STEPS + 1):
        start.clear(); start.update(tokens)
        worst.clear()
        for a in near:
            gain[a] = 0${r.contest === 3 && r.decide === 2 ? `
        rank.clear(); rank.update({(b, a): richer(b, a) for a in near for b in near[a]})` : ''}
${calls.join('\n')}
        assert sum(tokens.values()) + ${r.trades ? 'sum(sum(kind.values()) for kind in food)' : 'sum(ground.values())'} == TOKENS
        if len(near) < 3:
            break
    print("step", now, " agents", len(near), " links", len(links()))

play()
`;
}
