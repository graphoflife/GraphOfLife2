"""Branch T: worlds that grow by dividing like cells, tried outside the engine first.

    python3.12 lab/tissue.py look [workers]   T1: which way of sharing the neighbours makes a space?
    python3.12 lab/tissue.py grow [workers]   T2: grows the larger worlds that are still missing
    python3.12 lab/tissue.py                  T2: reads them, from notebook/data/tissue.jsonl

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


def divide(near, i, how, luck):
    child = len(near)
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


def grow(start, agents, how, who, seed):
    luck, near = random.Random(seed), {i: set(v) for i, v in start.items()}
    links = sum(map(len, near.values())) // 2
    while len(near) < agents and links <= DENSE * max(len(near), 50):
        i = luck.randrange(len(near))
        while who == "crowded":
            more = [j for j in sorted(near[i]) if len(near[j]) > len(near[i])]
            if not more:
                break
            i = luck.choice(more)
        links += divide(near, i, how, luck)
    return [(i, j) for i in near for j in near[i] if i < j]


STARTS = {"3 together": together(3), "4 together": together(4), "5 together": together(5), "6 together": together(6), "ring of 32": ring(32), "2 pairs": pairs(2), "3 pairs": pairs(3), "4 pairs": pairs(4), "5 pairs": pairs(5)}


def one(job):
    name, how, who, agents, seed = job
    links = grow(STARTS[name], agents, how, who, seed)
    n = len({i for link in links for i in link})
    return job, space.read(links, seed) if n == agents else n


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
            good = sum(abs(r["room"] - d) <= 0.5 and abs(r["walk"] - d) <= 0.5 and r["torn"] >= 0.9 for r in live)
            print(f"  {start}, {n} agents: {good} of {sum(r is not None for r in v)} are spaces of {d} dimensions and hold")
            middle += [statistics.median(r["waist"] for r in live)] if live else []
        if len(middle) == 2:
            print(f"  the waist becomes {middle[1] / middle[0]:.2f} times as wide")


if __name__ == "__main__":
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 2
    if "look" in sys.argv:
        print(space.HEAD)
        with ProcessPoolExecutor(workers) as pool:
            for (start, how, _, n, seed), r in pool.map(one, LOOK):
                name = f"{how}, {start}, seed {seed}"
                print(space.line(name, r) if isinstance(r, dict) else f"{name:<34} a ball at {r} agents", flush=True)
    elif "grow" in sys.argv:
        jobs = [(k, "even", "crowded", n, s) for n in SIZES for s in SEEDS for k in PAIRS]
        have = kept()
        with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
            for done in as_completed([pool.submit(one, j) for j in jobs if j not in have]):
                job, r = done.result()
                f.write(json.dumps({"world": job, "readings": r}, default=float) + "\n")
                f.flush()
        report()
    else:
        report()
