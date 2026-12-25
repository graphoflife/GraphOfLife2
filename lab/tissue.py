"""Branch T: worlds that grow by dividing like cells, tried outside the engine first.

    python3.12 lab/tissue.py look [workers]   T1: which way of sharing the neighbours makes a space?
    python3.12 lab/tissue.py grow [workers]   T2: grows the larger worlds that are still missing
    python3.12 lab/tissue.py                  T2: reads them, from notebook/data/tissue.jsonl
    python3.12 lab/tissue.py starts [workers] T5: how does the first network shape the one that emerges? Plays what is missing and reads it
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
import json, os, random, statistics, sys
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


def divide(near, i, how, luck, name=None):
    child = max(near) + 1 if name is None else name
    if how in ("loose", "even"):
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
                if r:
                    print(space.line(f"{start}, heir {heir}, seed {s}, age {age}", r) + f"{r['shape']:>7}{r['first agents left']:>8}" if isinstance(r, dict) else f"{start}, heir {heir}, seed {s}: ended before age {age}")


def report_starts():
    have = kept()
    print(space.HEAD + "  shape")
    for name, (start, kind) in FIRST.items():
        for s in (21, 22, 23):
            r = have.get((name, "even", "crowded", 2000, s))
            if r:
                print(space.line(f"{name} ({len(start)} agents), seed {s}", r) + f"{r['shape']:>7}" if isinstance(r, dict) else f"{name}, seed {s}: a ball at {r} agents")


if __name__ == "__main__":
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 2
    if "look" in sys.argv:
        print(space.HEAD)
        with ProcessPoolExecutor(workers) as pool:
            for (start, how, _, n, seed), r in pool.map(one, LOOK):
                name = f"{how}, {start}, seed {seed}"
                print(space.line(name, r) if isinstance(r, dict) else f"{name:<34} a ball at {r} agents", flush=True)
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
