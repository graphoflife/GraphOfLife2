"""Branch K: how large are the pieces that break off, and would they be as large in any network?

    python3.12 lab/broken.py            K1: how many pieces of each size broke off, for every doubling of the size
    python3.12 lab/broken.py known      K4: do we count rightly? A line, a tree grown by chance, a grid with links added
    python3.12 lab/broken.py cut        K4: what one broken link takes off, in the worlds and in their random twins

K4: only some links hold a piece on that would fall off without them. For each of those the smaller side is counted.
In how large a piece is an agent that falls off, on average? The twin is the same network dealt out again, its largest piece alone.
"""
import random, statistics, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
import atlas, critical, flow, forecast, knots

SEEDS, SIZES, STEPS = (13, 14, 15), (16384, 65536), 16384
LARGER, GROWS = 5, 1.5


def falls_off(near):
    """For every link whose loss tears the network, how many agents are on the smaller side."""
    root = next(iter(near))
    seen, low, size, sides = {root: 0}, {root: 0}, {root: 1}, []
    path = [(root, None, iter(near[root]))]
    while path:
        i, came, rest = path[-1]
        for j in rest:
            if j == came:
                continue
            if j in seen:
                low[i] = min(low[i], seen[j])
            else:
                seen[j] = low[j] = len(seen)
                size[j] = 1
                path.append((j, i, iter(near[j])))
                break
        else:
            path.pop()
            if came is not None:
                low[came] = min(low[came], low[i])
                size[came] += size[i]
                if low[i] > seen[came]:
                    sides.append(size[i])
    return sorted(min(s, len(near) - s) for s in sides)


def largest(near):
    keep = max(knots.parts(near, near), key=len)
    return {i: near[i] for i in keep}


def look(edges, seed):
    """Agents, the share of links that hold a piece on, how large those pieces are, and the largest. Then the same of the twin."""
    out = []
    for near in (largest(knots.net(edges)), largest(knots.net(knots.dealt(edges, seed)))):
        links, sides = sum(map(len, near.values())) / 2, falls_off(near)
        out += [len(near), len(sides) / links, critical.typical(sides) if sides else 0, max(sides, default=0)]
    return out


def world(job):
    law, tokens, seed, start = job
    out = subprocess.run(["nice", "-n", "19", atlas.GOL2, "links", critical.address(law, tokens, seed, start), str(STEPS)], capture_output=True, text=True, check=True).stdout
    return look([tuple(map(int, line.split())) for line in out.splitlines()], seed)


def known():
    luck, n, side = random.Random(1), 4096, 64
    grid = [(i, j) for i in range(n) for j in (i - i % side + (i + 1) % side, (i + side) % n)]
    print("network                          agents   links that hold a piece on   agent falls off with   largest")
    for name, edges in (("a line of 5", [(i, i + 1) for i in range(4)]), ("a ring of 5", [(i, (i + 1) % 5) for i in range(5)]),
                        ("a tree grown by chance", [(i, luck.randrange(i)) for i in range(1, n)]), ("a grid", grid)):
        near = knots.net(edges)
        sides = falls_off(near)
        print(f"{name:<30} {len(near):8,}   {len(sides) / len(edges):26.2f}   {critical.typical(sides) if sides else 0:20.1f}   {max(sides, default=0):7,}")


def cut():
    jobs = [(law, t, s, start) for t in reversed(SIZES) for law in flow.GROW for start in forecast.STARTS for s in SEEDS]
    with ProcessPoolExecutor(4) as pool:
        rows = dict(zip(jobs, pool.map(world, jobs)))
    print(f"{STEPS} steps, the middle of seeds {SEEDS}, at {SIZES[0]:,} and {SIZES[1]:,} tokens\n")
    print("law         start   links that hold a piece on: world, twin     agent falls off with, on average: world, twin        largest: world, twin")
    apart, grow = [], []
    for law in flow.GROW:
        far, up = [], []
        for start in forecast.STARTS:
            small, big = ([statistics.median(rows[law, t, s, start][k] for s in SEEDS) for k in range(8)] for t in SIZES)
            far.append(big[2] >= LARGER * big[6])
            up.append(big[2] >= GROWS * small[2])
            print(f"{law}  {start or 'ring':<5}      {small[1]:4.2f} {big[1]:4.2f}, {small[5]:4.2f} {big[5]:4.2f}                    {small[2]:7.1f} {big[2]:7.1f}, {small[6]:5.1f} {big[6]:5.1f}"
                  f"                        {small[3]:6,.0f} {big[3]:6,.0f}, {small[7]:3,.0f} {big[7]:3,.0f}")
        apart += [law] * all(far)
        grow += [law] * all(up)
    print(f"\nat least {LARGER} times larger than in the twin, both starts: {len(apart)} of {len(flow.GROW)}: {' '.join(apart)}")
    print(f"at least {GROWS} times larger in the larger world, both starts: {len(grow)} of {len(flow.GROW)}: {' '.join(grow)}")
    print("twins: the largest of all middles is", f"{max(statistics.median(r[6] for r in (rows[law, t, s, start] for s in SEEDS)) for law in flow.GROW for t in SIZES for start in forecast.STARTS):.1f}")


def sizes(db):
    seen = critical.finished(db)
    print("How many pieces broke off in the second half of a run, six seeds together. The columns: 1 agent, 2 to 3, 4 to 7, and so on.\nkept: how many are left with each doubling, from 8 to 1,023 agents, on average")
    for law in flow.GROW:
        for start in forecast.STARTS:
            for t in critical.SIZES:
                rows = [r for s in critical.SEEDS if (r := seen.get((critical.address(law, t, s, start), critical.LAWS[law])))]
                many = [sum(r.get(f"pieces_{1 << k}", 0) for r in rows) for k in range(18)]
                while many and not many[-1]:
                    many.pop()
                kept = (many[9] / many[3]) ** (1 / 6) if len(many) > 9 and many[3] else 0
                print(f"{law}  {start or 'ring':<5} {t:8,}   kept {kept:4.2f}   " + " ".join(f"{m:,.0f}" for m in many))


if __name__ == "__main__":
    known() if "known" in sys.argv else cut() if "cut" in sys.argv else sizes(atlas.connect())
