"""Branch L: does a network look the same after neighbours are merged into one agent, again and again?

    python3.12 lab/merge.py known     does the ruler know the answer where we know it?
    python3.12 lab/merge.py play      L1: plays the worlds, merges them and the same worlds with their links dealt out again
    python3.12 lab/merge.py           L1: reads what was merged

Agents are asked in the order of chance. Who is still free takes in its free neighbours.
Who is then alone in its group goes into the group of a neighbour, picked by chance. Each group is one agent of the next level.
(The older merging, which the page Structure used until this branch, left such agents alone. Then a star stays a star for ever, and even a grid turns into stars.)
"""
import json, os, random, statistics, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
import atlas, critical, forecast, knots

TOKENS, SEEDS, LEAST, SAME, OTHER = 65536, (13, 14, 15), 100, 0.1, 0.1
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STORE = f"{HERE}/notebook/data/merge.jsonl"


def merged(near, luck, older=False):
    order = sorted(near)
    luck.shuffle(order)
    group, size = {}, {}
    for i in order:
        if i not in group:
            free = [j for j in near[i] if j not in group]
            for j in (i, *free):
                group[j] = i
            size[i] = 1 + len(free)
    if not older:
        # Whoever is alone has only neighbours that were taken in by others.
        for i in [i for i, n in size.items() if n == 1 and near[i]]:
            group[i] = group[luck.choice(sorted(near[i]))]
    out = {g: set() for g in group.values()}
    for i, js in near.items():
        for j in js:
            if group[i] != group[j]:
                out[group[i]].add(group[j])
    return out


def levels(near, seed, older=False):
    """Agents, links for each agent, closed corners among all corners, and the share of all link ends held by the hundredth with most. Level by level."""
    luck, out = random.Random(seed), []
    while len(near) >= LEAST:
        ends = sorted(map(len, near.values()), reverse=True)
        corners = sum(d * (d - 1) for d in ends)
        closed = sum(len(near[i] & near[j]) for i in near for j in near[i])
        out.append((len(near), sum(ends) / 2 / len(ends), closed / max(corners, 1), sum(ends[:max(1, len(ends) // 100)]) / max(sum(ends), 1)))
        after = merged(near, luck, older)
        if len(after) > 0.9 * len(near):
            break
        near = after
    return out


def drift(rows, k=1):
    """By which power of the merging do the links of an agent grow? 0 is the same at every level. The first network is left out: it has details no later one has."""
    from math import log
    points = [(-log(r[0]), log(max(r[k], 1e-3))) for r in rows[1:]]
    if len(points) < 2:
        return float("nan")
    x, y = (statistics.mean(p[i] for p in points) for i in (0, 1))
    return sum((a - x) * (b - y) for a, b in points) / sum((a - x) ** 2 for a, _ in points)


def networks(n, side, seed):
    luck = random.Random(seed)
    at = lambda i, dx, dy: (i % side + dx) % side + (i // side + dy) % side * side
    grid = [(i, at(i, *d)) for i in range(n) for d in ((1, 0), (0, 1))]
    yield "a grid", grid
    yield "a grid with a few far links", grid + [(luck.randrange(n), luck.randrange(n)) for _ in range(n // 50)]
    yield "a tree grown by chance", [(i, luck.randrange(i)) for i in range(1, n)]
    yield "links by chance", [(luck.randrange(n), luck.randrange(n)) for _ in range(2 * n)]
    ends, hubs = [0, 1], [(0, 1)]
    for i in range(2, n):
        for j in {luck.choice(ends), luck.choice(ends)}:
            hubs.append((i, j))
            ends += [i, j]
    yield "hubs by chance", hubs


def one_known(job):
    name, edges, seed, older = job
    near = knots.net([(a, b) for a, b in edges if a != b])
    return name, older, levels({i: near[i] for i in max(knots.parts(near, near), key=len)}, seed, older)


def line(name, rows):
    return f"{name:<34} {drift(rows):6.2f}   " + "   ".join(f"{n:,}: {l:.2f}, {c:.2f}, {h:.2f}" for n, l, c, h in rows)


def known():
    print("drift: by which power of the merging the links of an agent grow. Then for every level the agents, links for each, closed corners, share of the hundredth with most links")
    jobs = [(name, edges, 1, older) for older in (True, False) for name, edges in networks(128 * 128, 128, 1)]
    with ProcessPoolExecutor(4) as pool:
        for name, older, rows in pool.map(one_known, jobs):
            print(line(name + (" (older)" if older else ""), rows))


def world(job):
    law, seed, start = job
    out = subprocess.run(["nice", "-n", "19", atlas.GOL2, "links", critical.address(law, TOKENS, seed, start), str(critical.LAWS[law])], capture_output=True, text=True, check=True).stdout
    edges = [tuple(map(int, l.split())) for l in out.splitlines()]
    twin = knots.net(knots.dealt(edges, seed))
    return levels(knots.net(edges), seed), levels({i: twin[i] for i in max(knots.parts(twin, twin), key=len)}, seed)


def play():
    """Each world is written down as soon as it is merged, so a run that was cut off goes on where it stopped."""
    have = stored() if os.path.exists(STORE) else {}
    jobs = [(law, s, start) for law in critical.LAWS for start in forecast.STARTS for s in SEEDS if critical.address(law, TOKENS, s, start) not in have]
    with ProcessPoolExecutor(4, initializer=os.nice, initargs=(19,)) as pool, open(STORE, "a") as f:
        for (law, s, start), (own, twin) in zip(jobs, pool.map(world, jobs)):
            print(json.dumps({"address": critical.address(law, TOKENS, s, start), "world": own, "twin": twin}), file=f, flush=True)


def stored():
    return {r["address"]: r for r in map(json.loads, open(STORE))}


def middle(values):
    """A world that has shrunk to so few agents that it cannot be merged twice is left out."""
    left = [v for v in values if v == v]
    return statistics.median(left) if left else float("nan")


def read():
    rows, same, other, small, size = stored(), [], [], 0, {}
    for law in critical.LAWS:
        d = {}
        for start in forecast.STARTS:
            pairs = [rows[critical.address(law, TOKENS, s, start)] for s in SEEDS]
            own, twin = ([drift(p[k]) for p in pairs] for k in ("world", "twin"))
            small += sum(x != x for x in own)
            d[start] = middle(own), middle(twin)
            print(f"{law}  {start or 'ring':<5} drift {d[start][0]:5.2f} ({' '.join(f'{x:.2f}' for x in own)})   twin {d[start][1]:5.2f}")
            for k in ("world", "twin"):
                print(f"   {k:<6}", line("", pairs[0][k])[42:])
        same += [law] * all(abs(a) <= SAME for a, _ in d.values())
        other += [law] * all(b - a >= OTHER for a, b in d.values())
        # How far a law drifts, up or down: the middle of its worlds from both starts.
        size[law] = middle([abs(d[s][0]) for s in d])
        ends = [rows[critical.address(law, TOKENS, s, start)] for s in SEEDS for start in forecast.STARTS]
        print(f"   from both starts: drift {size[law]:.3f} up or down; links for each agent at the last level: world {middle([p['world'][-1][1] for p in ends]):.2f}, twin {middle([p['twin'][-1][1] for p in ends]):.2f}")
    four = ("C4F3P1-B0H3-X2-L4K0", "C4F2P1-B0H4-X2-L4K0", "C4F2P1-B0H3-X2-L0K0", "C4F3P1-B0H3-X2-L0K0")
    print(f"\ndrift up or down: the four laws without a scale {middle([size[law] for law in four]):.3f}, the other ten {middle([size[law] for law in size if law not in four]):.3f}")
    print(f"left out, too small: {small}\nlooks the same, both starts: {len(same)} of {len(critical.LAWS)}: {' '.join(same)}\nchanges less than its twin, both starts: {len(other)} of {len(critical.LAWS)}: {' '.join(other)}")


if __name__ == "__main__":
    known() if "known" in sys.argv else play() if "play" in sys.argv else read()
