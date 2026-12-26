"""Branch T: worlds that grow by dividing like cells, tried outside the engine first.

    python3.12 lab/tissue.py look [workers]   T1: which way of sharing the neighbours makes a space?
    python3.12 lab/tissue.py grow [workers]   T2: grows the larger worlds that are still missing
    python3.12 lab/tissue.py                  T2: reads them, from notebook/data/tissue.jsonl
    python3.12 lab/tissue.py starts [workers] T5: how does the first network shape the one that emerges? Plays what is missing and reads it
    python3.12 lab/tissue.py lottery [workers] T7: a thousand small tangles by chance. Does any grow into a space?
    python3.12 lab/tissue.py first             T7, read afterwards: which tangles became a space?
    python3.12 lab/tissue.py cleaner [workers] T8: does a space become cleaner when it grows? Plays what is missing and reads it
    python3.12 lab/tissue.py dying [workers]  a look by hand: does a clean space stay clean while its agents die, and can a tangle become clean?
    python3.12 lab/tissue.py softly [workers] T10: the gentle way of dying. Plays what is missing and reads it
    python3.12 lab/tissue.py careful [workers] T12: nobody divides without a fair border. Plays what is missing and reads it
    python3.12 lab/tissue.py paid [workers]   T14: the same, and new links are paid with tokens of old ones. Plays what is missing and reads it
    python3.12 lab/tissue.py spread [workers] T14, looked at afterwards: where does disorder begin, and does it spread?
    python3.12 lab/tissue.py strict [workers] T15: the same once more, and everybody on a border knows somebody on each side
    python3.12 lab/tissue.py living [workers] T3: a space whose agents die. Plays what is missing and reads it

An agent divides. How are its neighbours shared between it and its child?

- border    One neighbour is chosen by chance. Those nearest to it, going from neighbour to neighbour, are one side, the rest
            is the other. The sides are made equal. Mother and child each keep one side, and **who stands at the border keeps
            both**. Then nothing is torn: whoever was linked with another that both knew still is.
- shortest  The same, but every neighbour is tried as the first one, and the agent divides where the border is shortest.
            A link for both sides is one link more, so this is the cheapest way to divide.
- smooth    The same, but the near side does not grow in waves. It takes in, one by one, whoever leaves the border shortest.
- loose     Like smooth, but every neighbour is tried as the first one. The agent takes the border with the fewest links
            inside, counted against its members: a closed ring has as many links as members, and each link across is one more.
            Of several such borders it takes the shortest.
- even      The same as loose, but of several such borders it takes one by chance. So no direction is preferred.
- halves    The same as border, but nobody keeps both. This is the digit H 1 of our laws.
- all       The child is linked to all neighbours of its mother. This is H 3 with room for all.

Who divides? `crowded`: somebody is chosen by chance, and as long as a neighbour has more
links, the turn goes to that one. `chance`: whoever is chosen.
Nobody ever sees more than its own neighbours, and which of them are linked with each other.
"""
import json, math, os, random, statistics, sys
from collections import Counter
from concurrent.futures import ProcessPoolExecutor, as_completed
import space

DENSE = 15  # More links than this for each agent: the world has collapsed into a ball.


def together(k):
    """k agents, each linked with each."""
    return {i: {j for j in range(k) if j != i} for i in range(k)}


def pairs(k):
    """k pairs. Everybody is linked with everybody but the other one of the own pair. 2 pairs are a square, 3 an octahedron."""
    return {i: {j for j in range(2 * k) if j // 2 != i // 2} for i in range(2 * k)}


def ring(k):
    return {i: {(i - 1) % k, (i + 1) % k} for i in range(k)}


def sides(near, i, luck, first=None):
    """The two sides of an agent's neighbours, and the border: who is on the far side and linked with the near one."""
    mine = near[i]
    order, first = [], luck.choice(sorted(mine)) if first is None else first
    seen, wave = {first}, [first]
    while True:
        while wave:
            order += wave
            wave = [j for j in {j for a in wave for j in near[a] & mine} if j not in seen]
            luck.shuffle(wave)
            seen.update(wave)
        rest = mine - seen
        if not rest:
            break
        wave = [luck.choice(sorted(rest))]
        seen.update(wave)
    one, touched = set(), set()
    for j in order:
        one.add(j)
        touched |= near[j] & mine
        border = touched - one
        if len(one) >= len(mine) - len(one) - len(border):
            return one, mine - one, border


def smooth(near, i, luck, first=None):
    """The two sides and the border, when the near side grows so that the border stays short."""
    mine = near[i]
    first = luck.choice(sorted(mine)) if first is None else first
    one, border = {first}, near[first] & mine
    while len(one) < len(mine) - len(one) - len(border):
        ways = sorted(border or mine - one)
        luck.shuffle(ways)
        j = min(ways, key=lambda j: len((near[j] & mine) - one - border))
        one.add(j)
        border = (border | near[j] & mine) - one
    return one, mine - one, border


def hangs(near, some):
    """Are they all in one piece, going only from one of them to the next?"""
    seen, wave = set(), [min(some)]
    while wave:
        j = wave.pop()
        if j not in seen:
            seen.add(j)
            wave += (near[j] & some) - seen
    return len(seen) == len(some)


def fair(near, i, luck, most=math.inf, both=False):
    """The careful way to share. On the border everybody knows equally many of the others, but not all know each other.
    And each side hangs together: the near one always does, because it grows from neighbour to neighbour. Of all such borders the one with the most equal sides, and with at most `most` agents on it.
    `both` (T15): everybody on the border also knows somebody on each side. None, if there is no such border: then the agent does not divide."""
    mine, best, found = near[i], None, None
    ways = sorted(mine)
    luck.shuffle(ways)
    for first in ways:
        one, border = {first}, near[first] & mine
        while len(one) + len(border) < len(mine):
            uneven = abs(len(mine) - len(border) - 2 * len(one))
            if len(border) <= most and (best is None or uneven < best):
                know = {len(near[j] & border) for j in border}
                if len(know) == 1 and know != {len(border) - 1} and hangs(near, mine - one - border) and not (both and any(not near[j] & (mine - one - border) for j in border)):
                    best, found = uneven, (set(one), mine - one, set(border))
            if not border:
                break
            wave = sorted(border)
            luck.shuffle(wave)
            j = min(wave, key=lambda j: len((near[j] & mine) - one - border))
            one.add(j)
            border = (border | near[j] & mine) - one
    return found


def divide(near, i, how, luck, name=None, most=math.inf, both=False):
    child = max(near) + 1 if name is None else name
    if how == "fair":
        if not (found := fair(near, i, luck, most, both)):
            return None
        one, other, border = found
    elif how in ("loose", "even"):
        ways = sorted(near[i])
        luck.shuffle(ways)
        one, other, border = min((smooth(near, i, luck, j) for j in ways), key=lambda way: (sum(len(near[j] & way[2]) for j in way[2]) / 2 - len(way[2]), len(way[2]) * (how == "loose")))
    elif how == "shortest":
        ways = sorted(near[i])
        luck.shuffle(ways)
        one, other, border = min((sides(near, i, luck, j) for j in ways), key=lambda way: len(way[2]))
    else:
        one, other, border = (smooth if how == "smooth" else sides)(near, i, luck)
    if how == "all":
        gets, leaves = set(near[i]), set()
    else:
        gets, leaves = other, other - (border if how != "halves" else set())
    near[child] = set(gets) | {i}
    for j in gets:
        near[j].add(child)
    for j in leaves:
        near[j].discard(i)
        near[i].discard(j)
    near[i].add(child)
    return len(gets) + 1 - len(leaves)


def die(near, i, how, luck):
    """An agent dies. One neighbour, the heir, is linked with all its neighbours. The change in links is given back.

    chance   any neighbour is the heir
    fit      the neighbour that already knows most of the others, so that the fewest links are new
    smooth   the neighbour with whom the fewest strangers are brought together: a stranger here is a friend of the heir
             that the dead one did not know, and that is linked with one the heir did not know. Each such pair would
             close a triangle that was open before. Of several, the one that is left with the fewest links
    nobody   there is no heir, and the links vanish
    """
    mine = near.pop(i)
    for j in mine:
        near[j].discard(i)
    if how == "nobody" or not mine:
        return -len(mine)
    ways = sorted(mine)
    luck.shuffle(ways)
    if how == "chance":
        heir = ways[0]
    elif how == "fit":
        heir = max(ways, key=lambda j: len(near[j] & mine))
    else:
        def cost(j):
            new, own = mine - near[j] - {j}, near[j] - mine
            return sum(len(near[k] & own) for k in new), len(near[j]) + len(new)
        heir = min(ways, key=cost)
    new = mine - near[heir] - {heir}
    for j in new:
        near[j].add(heir)
        near[heir].add(j)
    return len(new) - len(mine)


def lattice(side, ways):
    """Agents on a grid closed at its ends, in as many dimensions as a way is long. Each way leads to one neighbour, and back."""
    d = len(ways[0])
    at = lambda place: sum(x % side * side ** k for k, x in enumerate(place))
    near = {i: set() for i in range(side ** d)}
    for i in near:
        here = [i // side ** k % side for k in range(d)]
        for way in ways:
            j = at([x + w for x, w in zip(here, way)])
            near[i].add(j)
            near[j].add(i)
    return near


def corners():
    """The icosahedron: 12 agents with 5 links each."""
    near = {i: set() for i in range(12)}
    links = [(0, k) for k in range(1, 6)] + [(11, k) for k in range(6, 11)]
    for k in range(5):
        links += [(1 + k, 1 + (k + 1) % 5), (6 + k, 6 + (k + 1) % 5), (1 + k, 6 + k), (1 + k, 6 + (k + 1) % 5)]
    return linked(near, links)


def linked(near, links):
    for i, j in links:
        near[i].add(j)
        near[j].add(i)
    return near


def by_chance(k, links, seed=1):
    """In one piece: first a tree, then more links by chance."""
    luck, near = random.Random(seed), {i: set() for i in range(k)}
    linked(near, [(i, luck.randrange(i)) for i in range(1, k)])
    while sum(map(len, near.values())) < 2 * links:
        linked(near, [luck.sample(range(k), 2)])
    return near


def old_start(k=32, seed=1):
    """The first Graph of Life: each linked with the two next on each side of a ring, and every fifth link led elsewhere by chance."""
    luck, near = random.Random(seed), {i: set() for i in range(k)}
    for step in (1, 2):
        for i in range(k):
            j = (i + step) % k
            if luck.random() < 0.2:
                j = luck.choice([x for x in range(k) if x != i and x not in near[i]])
            linked(near, [(i, j)])
    return near


def joined(a, b):
    """Two networks with one link between them."""
    both = {**{i: set(v) for i, v in a.items()}, **{i + len(a): {j + len(a) for j in v} for i, v in b.items()}}
    return linked(both, [(0, len(a))])


def grow(start, agents, how, who, seed, whole=False):
    luck, near = random.Random(seed), {i: set(v) for i, v in start.items()}
    links = sum(map(len, near.values())) // 2
    while len(near) < agents and links <= DENSE * max(len(near), 50):
        i = luck.randrange(len(near))
        while who == "crowded":
            more = [j for j in sorted(near[i]) if len(near[j]) > len(near[i])]
            if not more:
                break
            i = luck.choice(more)
        links += divide(near, i, how, luck, len(near))
    return near if whole else [(i, j) for i in near for j in near[i] if i < j]


STARTS = {"3 together": together(3), "4 together": together(4), "5 together": together(5), "6 together": together(6), "ring of 32": ring(32), "2 pairs": pairs(2), "3 pairs": pairs(3), "4 pairs": pairs(4), "5 pairs": pairs(5)}


def trace(near, i):
    """How many triangles would be closed that were open before, if i died and its best neighbour became the heir (`smooth`)."""
    def cost(j):
        new, own = near[i] - near[j] - {j}, near[j] - near[i] - {i}
        return sum(len(near[k] & own) for k in new)
    return min(map(cost, near[i]))


def gentle(start, agents, seed, ages, few=True):
    """As `live` with the heir `smooth`, but nobody dies where it would leave a trace: then another one is asked.
    `few`: the turn to die walks to neighbours with fewer links, as the turn to divide walks to those with more."""
    luck = random.Random(seed + 1000)
    near = grow(start, agents, "even", "crowded", seed, whole=True)
    name, everybody = agents, list(near)
    for age in range(ages):
        died = asked = 0
        while died < agents:
            asked += 1
            if asked > 200 * agents:
                return
            gone = luck.choice(everybody)
            while few and (less := [j for j in sorted(near[gone]) if len(near[j]) < len(near[gone])]):
                gone = luck.choice(less)
            if trace(near, gone):
                continue
            k = everybody.index(gone)
            everybody[k] = everybody[-1]
            everybody.pop()
            die(near, gone, "smooth", luck)
            i = luck.choice(everybody)
            while more := [j for j in sorted(near[i]) if len(near[j]) > len(near[i])]:
                i = luck.choice(more)
            divide(near, i, "even", luck, name)
            everybody.append(name)
            name, died = name + 1, died + 1
        yield age + 1, [(i, j) for i in near for j in near[i] if i < j], sum(i < agents for i in near)


AGES = (0, 1, 2, 5, 10, 20, 40)


def who_dies(near, everybody, luck):
    """Somebody who can die without a trace. The turn walks to fewer links, and if that one cannot, somebody else is asked."""
    for _ in range(20 * len(everybody) + 1000):
        gone = luck.choice(everybody)
        while less := [j for j in sorted(near[gone]) if len(near[j]) < len(near[gone])]:
            gone = luck.choice(less)
        if trace(near, gone):
            gone = luck.choice(everybody)
        if not trace(near, gone):
            return gone


def careful_birth(near, everybody, luck, name, both=False):
    """Somebody with a fair border divides, and is given out. The turn walks to more links, and if that one cannot, somebody else is asked."""
    for _ in range(20 * len(everybody) + 1000):
        i = luck.choice(everybody)
        while more := [j for j in sorted(near[i]) if len(near[j]) > len(near[i])]:
            i = luck.choice(more)
        if divide(near, i, "fair", luck, name, both=both) is None:
            i = luck.choice(everybody)
            if divide(near, i, "fair", luck, name, both=both) is None:
                continue
        everybody.append(name)
        return i


def careful(start, agents, seed, ages, both=False):
    """T12. Nobody dies where it would leave a trace, and nobody divides without a fair border.
    After growing (age 0) and after each age: the links, and how many of those who were there at age 0 are left. It ends when nobody can act."""
    luck, near = random.Random(seed), {i: set(v) for i, v in start.items()}
    name, everybody = len(near), list(near)
    while len(near) < agents:
        if careful_birth(near, everybody, luck, name, both) is None:
            return
        name += 1
    first = set(everybody)
    yield 0, near, len(first)
    for age in range(ages):
        for _ in range(agents):
            if (gone := who_dies(near, everybody, luck)) is None:
                return
            k = everybody.index(gone)
            everybody[k] = everybody[-1]
            everybody.pop()
            die(near, gone, "smooth", luck)
            if careful_birth(near, everybody, luck, name) is None:
                return
            name += 1
        yield age + 1, near, sum(i in first for i in near)


def paid_turn(near, everybody, free, agents, luck, name, both=False):
    """One agent dies, its links become free tokens, all free tokens go one step, and who can pay for a border divides.
    Given out: the dead one, its neighbours, the heir, the free tokens, and each mother with her child."""
    gone = who_dies(near, everybody, luck)
    if gone is None:
        return None
    mine, k, births = set(near[gone]), everybody.index(gone), []
    everybody[k] = everybody[-1]
    everybody.pop()
    lost = -die(near, gone, "smooth", luck)
    heir = next(j for j in sorted(mine) if mine - {j} <= near[j])
    free = [heir if p == gone else p for p in free] + [heir] * lost
    free = [luck.choice(sorted(near[p])) for p in free]
    has = Counter(free)
    for _ in range(60):
        if len(near) >= agents or not free:
            break
        # Half of the time somebody by chance is asked, half of the time somebody with a free token. Then, half of the time, the turn walks to more links.
        i = luck.choice(everybody) if luck.random() < 0.5 else luck.choice(free)
        if luck.random() < 0.5:
            while more := [j for j in sorted(near[i]) if len(near[j]) > len(near[i])]:
                i = luck.choice(more)
        reach = [i] + sorted(near[i])
        cost = divide(near, i, "fair", luck, name, sum(has[j] for j in reach) - 1, both)
        if cost is None:
            continue
        everybody.append(name)
        births.append((i, name))
        name += 1
        for j in reach:
            while cost and has[j]:
                has[j] -= 1
                free.remove(j)
                cost -= 1
    return gone, mine, heir, free, births


def paid(start, agents, seed, ages, both=False):
    """T14. As `careful`, but links are paid for. A link that vanishes leaves a token with the heir. Free tokens wander, one step
    in each turn. A new link costs a token, from the mother or one of her neighbours. So the links and the free tokens together
    stay as many as at age 0. Who cannot pay for a border looks for a shorter one, and if nobody can pay, nobody is born in this turn.
    T15: `both`, everybody on a border knows somebody on each side."""
    begin = next(careful(start, agents, seed, 0, both), None)
    if begin is None:
        return
    near, luck, free = begin[1], random.Random(seed + 2000), []
    everybody, first, name = list(near), set(near), max(near) + 1
    yield 0, near, len(first), 0
    for age in range(ages):
        for _ in range(agents):
            if (turn := paid_turn(near, everybody, free, agents, luck, name, both)) is None:
                return
            free = turn[3]
            name += len(turn[4])
        yield age + 1, near, sum(i in first for i in near), len(free)


FLAT = 1 / (1 - 2 * math.pi / math.acos(1 / 3) / 6)  # Links for each agent if a flat space of three dimensions is filled with equal tetrahedra, on average.
PAID = [("4 pairs", 8000, s) for s in (71, 72, 73)] + [("4 pairs", 2000, s) for s in range(71, 77)] + [("tangle", 2000, k) for k in (416, 230, 747, 859)] + [("3 pairs", 2000, s) for s in (71, 72, 73)]


def paid_life(job, ages=None, both=False):
    start, agents, seed = job
    begin, out = STARTS[start] if start in STARTS else tangle(seed), {}
    for age, near, old, free in paid(begin, agents, seed, ages or (10 if agents > 2000 else 20), both):
        if age in AGES:
            links = [(i, j) for i in near for j in near[i] if i < j]
            surface, clean = space.inside(links)
            out[age] = {**space.read(links, seed), "in a surface": surface, "in a space": clean, "first agents left": old, "free tokens": free}
    return job, out


def strict_life(job):
    """T15. The worlds of T14 once more, twice as old, with borders that touch both sides."""
    return paid_life(job, 20 if job[1] > 2000 or job[0] == "3 pairs" else 40, True)


def spread(seed, ages=6):
    """T14, looked at afterwards: a world from four pairs, played again. After each age: the agents outside a clean space, the lumps
    they form, how many borders so far did not touch both sides, and how many of these were in a clean place."""
    global fair
    usual, bad, before, out = fair, 0, 0, []

    def outside(near, some):
        return {i for i in some if not space.inside([(i, j) for j in near[i]] + [(j, k) for j in near[i] for k in near[j] & near[i] if j < k], [i])[1]}

    def watched(near, i, luck, most=math.inf, both=False):
        nonlocal bad, before
        if found := usual(near, i, luck, most, both):
            _, other, border = found
            if any(not near[j] & (other - border) for j in border):
                bad += 1
                before += not outside(near, [i])
        return found

    fair = watched
    for age, near, _, _ in paid(STARTS["4 pairs"], 2000, seed, ages):
        rest, lumps = outside(near, near), []
        while rest:
            wave, size = [rest.pop()], 1
            while wave:
                more = {j for a in wave for j in near[a]} & rest
                rest -= more
                size += len(more)
                wave = more
            lumps.append(size)
        out.append((age, sorted(lumps, reverse=True), bad, before))
    fair = usual
    return seed, out


def careful_life(job):
    start, agents, seed = job
    begin, out = STARTS[start] if start in STARTS else tangle(seed), {}
    for age, near, old in careful(begin, agents, seed, 10):
        if age in AGES:
            links = [(i, j) for i in near for j in near[i] if i < j]
            surface, clean = space.inside(links)
            out[age] = {**space.read(links, seed), "in a surface": surface, "in a space": clean, "first agents left": old}
    return job, out


# T12. The same six tangles as in T10.
CAREFUL = [("4 pairs", 8000, s) for s in (61, 62, 63)] + [("4 pairs", 2000, s) for s in range(61, 67)] + [("tangle", 2000, k) for k in (416, 230, 196, 163, 747, 859)] + [("3 pairs", 2000, s) for s in (61, 62, 63)]


def report_careful(way="careful", worlds=CAREFUL):
    have = kept()
    print(space.HEAD + "  clean  first left")
    for start, agents in dict.fromkeys(j[:2] for j in worlds):
        d, seeds, ends = PAIRS.get(start, 3), [j[2] for j in worlds if j[:2] == (start, agents)], {}
        for s in seeds:
            for age in AGES:
                if r := have.get((start, way, agents, age, s)):
                    ends.setdefault(age, []).append(r)
                    print(space.line(f"{start}, seed {s}, age {age}", r) + f"{r['in a surface' if d == 2 else 'in a space']:7.2f}{r['first agents left']:>8}")
        for age, v in sorted(ends.items()):
            clean = [r["in a surface" if d == 2 else "in a space"] for r in v]
            print(f"  {start}, {agents} agents, age {age}: {len(v)} of {len(seeds)} worlds, {sum(is_space(r, d) for r in v)} are spaces of {d} dimensions and hold. Clean: {min(clean):.3f} to {max(clean):.3f}, middle {statistics.median(clean):.3f}. Links for each agent {statistics.median(r['links_per_agent'] for r in v):.2f}, room {statistics.median(r['room'] for r in v):.2f}, walk {statistics.median(r['walk'] for r in v):.2f}")
    if way in ("paid", "strict"):
        print(f"  a flat space filled with equal tetrahedra would have {FLAT:.2f} links for each agent")


def try_dying(job):
    start, way, agents, seed = job
    begin = STARTS[start] if start in STARTS else tangle(int(start.split()[1]))
    world = live(begin, agents, "smooth", seed, 4) if way == "as in T3" else gentle(begin, agents, seed, 4)
    out = [space.inside(grow(begin, agents, "even", "crowded", seed))]
    return job, out + [space.inside(links) for _, links, _ in world]


def live(start, agents, heir, seed, ages):
    """Grows a space, and then one agent dies by chance and another divides, again and again.
    After each age, in which as many died as there are agents, the links are given out, and how many of the first agents are left."""
    luck = random.Random(seed + 1000)
    near = grow(start, agents, "even", "crowded", seed, whole=True)
    name, everybody, links = agents, list(near), sum(map(len, near.values())) // 2
    for age in range(ages):
        for _ in range(agents):
            k = luck.randrange(len(everybody))
            gone, everybody[k] = everybody[k], everybody[-1]
            everybody.pop()
            links += die(near, gone, heir, luck)
            i = luck.choice(everybody)
            while more := [j for j in sorted(near[i]) if len(near[j]) > len(near[i])]:
                i = luck.choice(more)
            if not near[i]:
                return
            links += divide(near, i, "even", luck, name)
            everybody.append(name)
            name += 1
            if links > DENSE * agents:
                return
        yield age + 1, [(i, j) for i in near for j in near[i] if i < j], sum(i < agents for i in near)


ALL_WAYS = [(x, y, z) for x in (0, 1) for y in (0, 1) for z in (0, 1) if x + y + z]
# T5. The first network, and what it is: how many dimensions its smallest neighbourhoods have, or what is wrong with them.
FIRST = {
    "square": (pairs(2), 1), "octahedron": (pairs(3), 2), "icosahedron": (corners(), 2), "doughnut": (lattice(6, [(0, 1), (1, 0), (1, 1)]), 2),
    "4 pairs": (pairs(4), 3), "doughnut of space": (lattice(5, ALL_WAYS), 3),
    "tree": (by_chance(32, 31), "thread"), "grid of cubes": (lattice(4, [(1, 0, 0), (0, 1, 0), (0, 0, 1)]), "thread"),
    "4 together": (together(4), "tangle"), "5 together": (together(5), "tangle"), "old start": (old_start(), "tangle"), "by chance": (by_chance(32, 96), "tangle"),
    "surface and space": (joined(pairs(3), pairs(4)), "both"),
}
STARTS.update({name: start for name, (start, _) in FIRST.items()})


def holes(links):
    """Agents less links plus triangles. For a closed surface it is 2, and 2 less for every hole through it: 0 for a doughnut."""
    near = {}
    for i, j in links:
        near.setdefault(i, set()).add(j)
        near.setdefault(j, set()).add(i)
    return len(near) - len(links) + sum(len(near[i] & near[j]) for i, j in links) // 3


def one(job):
    name, how, who, agents, seed = job
    links = grow(STARTS[name], agents, how, who, seed)
    n = len({i for link in links for i in link})
    return job, {**space.read(links, seed), "shape": holes(links)} if n == agents else n


LOOK = [("5 together", "halves", "crowded", 1000, 1), ("3 pairs", "border", "crowded", 1000, 1), ("4 pairs", "border", "crowded", 1000, 1)] + [
    ("4 pairs", "smooth", "crowded", n, s) for n in (500, 2000) for s in (1, 2, 3)] + [("4 pairs", "loose", "crowded", 2000, s) for s in (1, 2, 3)] + [
    ("4 pairs", "even", "crowded", 2000, s) for s in range(1, 7)] + [(k, "even", "crowded", 1000, s) for k in ("5 pairs", "5 together") for s in (1, 2)]
SIZES, SEEDS, PAIRS = (4000, 16000), range(11, 17), {"3 pairs": 2, "4 pairs": 3}
STORE = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "notebook/data/tissue.jsonl")


def kept():
    return {tuple(r["world"]): r["readings"] for r in map(json.loads, open(STORE))} if os.path.exists(STORE) else {}


def report():
    have = kept()
    print(space.HEAD)
    for start, d in PAIRS.items():
        middle = []
        for n in SIZES:
            v = [have.get((start, "even", "crowded", n, s)) for s in SEEDS]
            for s, r in zip(SEEDS, v):
                if r:
                    print(space.line(f"{start}, seed {s}", r) if isinstance(r, dict) else f"{start}, seed {s}: a ball at {r} agents")
            live = [r for r in v if isinstance(r, dict)]
            good = sum(is_space(r, d) for r in live)
            print(f"  {start}, {n} agents: {good} of {sum(r is not None for r in v)} are spaces of {d} dimensions and hold")
            middle += [statistics.median(r["waist"] for r in live)] if live else []
        if len(middle) == 2:
            print(f"  the waist becomes {middle[1] / middle[0]:.2f} times as wide")


def is_space(r, d):
    return abs(r["room"] - d) <= 0.5 and abs(r["walk"] - d) <= 0.5 and r["torn"] >= 0.9


LIVING = [(k, "smooth", s) for s in range(31, 37) for k in PAIRS] + [("4 pairs", "chance", s) for s in range(31, 34)]


def next_cleanest():
    """T10: the six tangles that follow after the four cleanest."""
    good = {k: r for k, r in woven().items() if is_space(r, 3)}
    return sorted(good, key=lambda k: -good[k]["in a space"])[4:10]


def soft_life(job):
    """A gentle life of ten ages. If nobody can be found who dies without a trace, it ends."""
    start, seed = job
    begin = STARTS[start] if start in STARTS else tangle(seed)
    links = grow(begin, 2000, "even", "crowded", seed)
    out = {0: {**space.read(links, seed), "in a space": space.inside(links)[1], "first agents left": 2000}}
    for age, links, old in gentle(begin, 2000, seed, 10):
        if age in (1, 2, 5, 10):
            out[age] = {**space.read(links, seed), "in a space": space.inside(links)[1], "first agents left": old}
    return job, out


def report_softly():
    have = kept()
    print(space.HEAD + "  clean  first left")
    for start, seeds in (("4 pairs", range(51, 57)), ("tangle", next_cleanest())):
        ends = []
        for s in seeds:
            for age in (0, 1, 2, 5, 10):
                if r := have.get((start, "gentle", age, s)):
                    print(space.line(f"{start}, seed {s}, age {age}", r) + f"{r['in a space']:7.2f}{r['first agents left']:>8}")
                    if age == 10:
                        ends.append((is_space(r, 3), have[(start, "gentle", 0, s)]["in a space"], r["in a space"]))
        if ends:
            print(f"  {start}: {len(ends)} worlds reached age 10, {sum(e[0] for e in ends)} are spaces of 3 dimensions and hold. In a clean space, middle: {statistics.median(e[1] for e in ends):.2f} -> {statistics.median(e[2] for e in ends):.2f}, higher in {sum(e[2] > e[1] for e in ends)}")


def one_life(job):
    start, heir, seed = job
    out = []
    for age, links, old in live(STARTS[start], 2000, heir, seed, 10):
        if age in (1, 2, 5, 10):
            out.append((age, {**space.read(links, seed), "shape": holes(links), "first agents left": old}))
    return job, out


def report_living():
    have = kept()
    print(space.HEAD + "  shape  first left")
    for start, heir in (("3 pairs", "smooth"), ("4 pairs", "smooth"), ("4 pairs", "chance")):
        for s in range(31, 37):
            for age in (1, 2, 5, 10):
                r = have.get((start, "living", heir, age, s))
                if r is not None:
                    print(space.line(f"{start}, heir {heir}, seed {s}, age {age}", r) + f"{r['shape']:>7}{r['first agents left']:>8}" if isinstance(r, dict) else f"{start}, heir {heir}, seed {s}: ended before age {age}")
        for age in (1, 2, 5, 10):
            v = [have[k] for s in range(31, 37) if (k := (start, "living", heir, age, s)) in have]
            print(f"  {start}, heir {heir}, age {age}: {sum(isinstance(r, dict) and is_space(r, PAIRS[start]) for r in v)} of {len(v)} are spaces of {PAIRS[start]} dimensions and hold")


TANGLES = 1000


def tangle(k):
    """6 to 12 agents. Each two of them are linked with one chance, which lies between a half and 0.95."""
    luck = random.Random(f"tangle {k}")
    n, chance = luck.randint(6, 12), luck.uniform(0.5, 0.95)
    near = {i: set() for i in range(n)}
    linked(near, [(i, j) for i in near for j in near if i < j and luck.random() < chance])
    # Who is not joined to the first agent is left out.
    seen, wave = {0}, [0]
    while wave:
        wave = [j for j in {j for a in wave for j in near[a]} if j not in seen]
        seen.update(wave)
    name = {i: k for k, i in enumerate(sorted(seen))}
    return {name[i]: {name[j] for j in near[i]} for i in seen}


def draw(k):
    """Grown to 300 agents first. Who is neither a ball nor made of threads goes on to 2,000."""
    start = tangle(k)
    if len(start) < 4:
        return k, {"start": [len(start), 0], "end": "too small"}
    first = [len(start), sum(map(len, start.values())) // 2]
    small = grow(start, 300, "even", "crowded", k)
    n = len({i for link in small for i in link})
    if n < 300:
        return k, {"start": first, "end": "ball"}
    inner, share = space.core(small)
    if share < 1 / 3:
        return k, {"start": first, "end": "threads"}
    large = grow(start, 2000, "even", "crowded", k)
    if len({i for link in large for i in link}) < 2000:
        return k, {"start": first, "end": "ball"}
    return k, {"start": first, "end": "woven", "core": space.read_core(large, k)}


def woven():
    """T7: the cores of the tangles that became a woven network. The gentle lives of T10 have longer names in the store."""
    return {k[1]: v["core"] for k, v in kept().items() if k[0] == "tangle" and len(k) == 2 and v["end"] == "woven" and v["core"]["agents"] >= 1000}


def cleanest():
    """The four tangles whose worlds are spaces of three dimensions with the most agents inside a clean space."""
    good = {k: r for k, r in woven().items() if is_space(r, 3)}
    return sorted(good, key=lambda k: -good[k]["in a space"])[:4]


def middling():
    """T8: the first twelve tangles that grew into three dimensions, but are neither clean nor spoiled."""
    good = {k: r for k, r in woven().items() if is_space(r, 3)}
    return [k for k in sorted(good) if 0.3 <= good[k]["in a space"] <= 0.7][:12]


def report_cleaner():
    have, chosen = kept(), middling()
    print("share in a clean space with 2,000 and with 16,000 agents")
    ends = []
    for k in chosen:
        if r := have.get(("large tangle", k)):
            ends.append((have[("tangle", k)]["core"]["in a space"], r["in a space"], is_space(r, 3)))
            print(f"  tangle {k:>3}: {ends[-1][0]:.2f} -> {ends[-1][1]:.2f}   room {r['room']:.2f}, walk {r['walk']:.2f}, torn {r['torn']:.2f}" + ("" if ends[-1][2] else "   not three dimensions"))
    if ends:
        print(f"{len(ends)} of {len(chosen)} read. Higher in {sum(b > a for a, b, _ in ends)}, middle {statistics.median(a for a, _, _ in ends):.2f} -> {statistics.median(b for _, b, _ in ends):.2f}, still three dimensions {sum(c for _, _, c in ends)}")


def report_first():
    """T7, read afterwards: which tangles became a space?"""
    print("share of pairs linked at the start, tangles, three dimensions, two dimensions")
    groups = {}
    for k, r in woven().items():
        start = tangle(k)
        groups.setdefault(int(10 * sum(map(len, start.values())) / len(start) / (len(start) - 1) + 1e-9), []).append(r)
    for g in sorted(groups):
        print(f"  {g / 10:.1f}{len(groups[g]):>6}{sum(is_space(r, 3) for r in groups[g]):>6}{sum(is_space(r, 2) for r in groups[g]):>6}")


def draw_large(k):
    links = grow(tangle(k), 16000, "even", "crowded", k)
    return k, space.read_core(links, k)


def report_lottery():
    have = {k[1]: v for k, v in kept().items() if k[0] == "tangle" and len(k) == 2}
    ends = [v["end"] for v in have.values()]
    print(f"{len(have)} tangles:", ", ".join(f"{ends.count(e)} {e}" for e in sorted(set(ends))))
    for d in (1, 2, 3, 4):
        good = {k: r for k, r in woven().items() if is_space(r, d)}
        clean = sum(r["in a surface" if d == 2 else "in a space"] >= 0.5 for r in good.values())
        print(f"  a core of {d} dimensions that holds: {len(good)}" + (f", {clean} of them with at least half of the agents inside a clean {'surface' if d == 2 else 'space'}" if d in (2, 3) else ""))
        for k in sorted(good, key=lambda k: -good[k]['in a space'])[:12] if d == 3 else ():
            r = good[k]
            print(f"    tangle {k}: {have[k]['start'][0]} agents, {have[k]['start'][1]} links. Core {r['core']:.2f}, links {r['links_per_agent']:.2f}, hub {r['hub']}, room {r['room']:.2f}, walk {r['walk']:.2f}, in a clean space {r['in a space']:.2f}")
    for (_, k), r in ((k, v) for k, v in kept().items() if k[0] == "large tangle" and k[1] in cleanest()):
        print(f"  tangle {k} with {r['everybody']} agents: core {r['core']:.2f}, links {r['links_per_agent']:.2f}, hub {r['hub']}, room {r['room']:.2f}, walk {r['walk']:.2f}, torn {r['torn']:.2f}, in a clean space {r['in a space']:.2f}")


def report_starts():
    have = kept()
    print(space.HEAD + "  shape")
    for name, (start, kind) in FIRST.items():
        for s in (21, 22, 23):
            r = have.get((name, "even", "crowded", 2000, s))
            if r:
                print(space.line(f"{name} ({len(start)} agents), seed {s}", r) + f"{r['shape']:>7}" if isinstance(r, dict) else f"{name}, seed {s}: a ball at {r} agents")
    print("\nworlds that are a space and hold")
    for name in FIRST:
        v = [r for s in (21, 22, 23) if isinstance(r := have.get((name, "even", "crowded", 2000, s)), dict)]
        print(f"  {name}: " + ", ".join(f"{sum(is_space(r, d) for r in v)} of {d}" for d in (2, 3)) + f" dimensions, out of {len(v)}")


if __name__ == "__main__":
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 2
    if "look" in sys.argv:
        print(space.HEAD)
        with ProcessPoolExecutor(workers) as pool:
            for (start, how, _, n, seed), r in pool.map(one, LOOK):
                name = f"{how}, {start}, seed {seed}"
                print(space.line(name, r) if isinstance(r, dict) else f"{name:<34} a ball at {r} agents", flush=True)
    elif "dying" in sys.argv:
        jobs = [(start, way, 300, 3) for start in ("3 pairs", "4 pairs", "tangle 900011") for way in ("as in T3", "gentle")]
        print("300 agents, share in a clean surface / in a clean space, at the start and after each age")
        with ProcessPoolExecutor(workers) as pool:
            for (start, way, _, _), v in pool.map(try_dying, jobs):
                print(f"{start:<15}{way:<10}" + "".join(f"{a:8.2f} /{b:5.2f}" for a, b in v), flush=True)
    elif "spread" in sys.argv:
        print("age: agents outside a clean space, in lumps / borders that do not touch both sides / of these in a clean place")
        with ProcessPoolExecutor(workers) as pool:
            for seed, out in pool.map(spread, range(71, 77)):
                print(f"seed {seed}   " + "   ".join(f"{age}: {'+'.join(map(str, lumps)) or 0} / {bad} / {before}" for age, lumps, bad, before in out), flush=True)
    elif "first" in sys.argv:
        report_first()
    elif "cleaner" in sys.argv:
        have = kept()
        with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
            for k, r in pool.map(draw_large, [k for k in middling() if ("large tangle", k) not in have]):
                f.write(json.dumps({"world": ("large tangle", k), "readings": r}, default=float) + "\n")
                f.flush()
        report_cleaner()
    elif "lottery" in sys.argv:
        have = kept()
        with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
            for k, r in pool.map(draw, [k for k in range(TANGLES) if ("tangle", k) not in have], chunksize=8):
                f.write(json.dumps({"world": ("tangle", k), "readings": r}, default=float) + "\n")
                f.flush()
            have = kept()
            for k, r in pool.map(draw_large, [k for k in cleanest() if ("large tangle", k) not in have]):
                f.write(json.dumps({"world": ("large tangle", k), "readings": r}, default=float) + "\n")
                f.flush()
        report_lottery()
    elif "softly" in sys.argv:
        have = kept()
        jobs = [("4 pairs", s) for s in range(51, 57)] + [("tangle", k) for k in next_cleanest()]
        with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
            for done in as_completed([pool.submit(soft_life, j) for j in jobs if (j[0], "gentle", 0, j[1]) not in have]):
                (start, seed), out = done.result()
                for age, r in out.items():
                    f.write(json.dumps({"world": (start, "gentle", age, seed), "readings": r}, default=float) + "\n")
                f.flush()
        report_softly()
    elif {"careful", "paid", "strict"} & set(sys.argv):
        have = kept()
        way, life, worlds = ("strict", strict_life, PAID) if "strict" in sys.argv else ("paid", paid_life, PAID) if "paid" in sys.argv else ("careful", careful_life, CAREFUL)
        with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
            for done in as_completed([pool.submit(life, j) for j in worlds if (j[0], way, j[1], 0, j[2]) not in have]):
                (start, agents, seed), out = done.result()
                for age, r in out.items():
                    f.write(json.dumps({"world": (start, way, agents, age, seed), "readings": r}, default=float) + "\n")
                f.flush()
        report_careful(way, worlds)
    elif "living" in sys.argv:
        have = kept()
        with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
            for done in as_completed([pool.submit(one_life, j) for j in LIVING if (j[0], "living", j[1], 10, j[2]) not in have]):
                (start, heir, seed), out = done.result()
                for age in (1, 2, 5, 10):
                    f.write(json.dumps({"world": (start, "living", heir, age, seed), "readings": dict(out).get(age, 0)}, default=float) + "\n")
                f.flush()
        report_living()
    elif "grow" in sys.argv or "starts" in sys.argv:
        jobs = [(k, "even", "crowded", n, s) for n in SIZES for s in SEEDS for k in PAIRS] if "grow" in sys.argv else [(k, "even", "crowded", 2000, s) for s in (21, 22, 23) for k in FIRST]
        have = kept()
        with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
            for done in as_completed([pool.submit(one, j) for j in jobs if j not in have]):
                job, r = done.result()
                f.write(json.dumps({"world": job, "readings": r}, default=float) + "\n")
                f.flush()
        (report if "grow" in sys.argv else report_starts)()
    else:
        report()
