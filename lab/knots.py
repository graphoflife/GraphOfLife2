"""Does a law have one crowded centre, or many? Counts the dense knots of the three laws that grew in I6, and of one that grew in I4.

    python3.12 lab/knots.py
    python3.12 lab/knots.py C4F3P1-B1H2-X3-L6K0 C4F3P1-B1H3-X3-L6K0     other laws

Take away every agent with fewer than k links, again and again until all that are left have k links to each other. What is left at a high k is crowded.
Raise k step by step. When what is left splits into two parts with at least LEAST agents each, there are two knots. So a knot is a peak in a landscape of crowding.
The same network dealt out again, with the same number of links for every agent, says how many knots chance makes.
"""
import random, statistics, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
import atlas, forecast

LAWS, SEEDS, STEPS, LEAST = ("C4F3P0-B0H2-X3-L4K0", "C4F3P0-B0H2-X2-L4K0", "C4F3P1-B0H3-X2-L2K0", "C4F2P3-B0H3-X2-L4K0"), (7, 8, 9), 4096, 10


def net(edges):
    out = {}
    for a, b in edges:
        out.setdefault(a, set()).add(b)
        out.setdefault(b, set()).add(a)
    return out


def dealt(edges, seed):
    """Every agent keeps its number of links. Ten swaps for every link."""
    luck, edges = random.Random(seed), [tuple(e) for e in edges]
    has = {frozenset(e) for e in edges}
    for _ in range(10 * len(edges)):
        i, j = luck.randrange(len(edges)), luck.randrange(len(edges))
        (a, b), (c, d) = edges[i], edges[j]
        if luck.random() < 0.5:
            c, d = d, c
        new = frozenset((a, d)), frozenset((c, b))
        if len({a, b, c, d}) < 4 or new[0] in has or new[1] in has:
            continue
        has -= {frozenset((a, b)), frozenset((c, d))}
        has |= set(new)
        edges[i], edges[j] = (a, d), (c, b)
    return edges


def parts(near, alive):
    left = set(alive)
    while left:
        part, edge = set(), [left.pop()]
        while edge:
            i = edge.pop()
            part.add(i)
            new = near[i] & left
            left -= new
            edge.extend(new)
        yield part


def knots(near):
    """How many peaks, how many agents the largest peak has, and at which k the last is gone."""
    peaks, alive, k = [], set(near), 1
    while alive:
        k += 1
        inside, gone = {i: len(near[i] & alive) for i in alive}, [i for i in alive if len(near[i] & alive) < k]
        while gone:
            i = gone.pop()
            if i in alive:
                alive.discard(i)
                for j in near[i] & alive:
                    inside[j] -= 1
                    if inside[j] < k:
                        gone.append(j)
        now = [p for p in parts(near, alive) if len(p) >= LEAST]
        # A peak of the level below is one unless something inside it is left.
        inner = set().union(*now) if now else set()
        peaks = [p for p in peaks if not p & inner] + now
    return len(peaks), max(map(len, peaks), default=0), k - 1


def look(job):
    law, tokens, seed, start = job
    out = subprocess.run(["nice", "-n", "19", atlas.GOL2, "links", forecast.address(law, tokens, seed, start), str(STEPS)], capture_output=True, text=True, check=True).stdout
    edges = [tuple(map(int, line.split())) for line in out.splitlines()]
    return (len(net(edges)), *knots(net(edges)), knots(net(dealt(edges, seed)))[0])


if __name__ == "__main__":
    laws = sys.argv[1:] or LAWS
    jobs = [(law, t, s, start) for law in laws for start in forecast.STARTS for t in forecast.SIZES for s in SEEDS]
    print(f"{STEPS} steps, the middle of seeds {SEEDS}\n\nlaw        start        tokens  agents   knots (each seed)   dealt again   agents in the largest   most links inside")
    with ProcessPoolExecutor(3) as pool:
        rows = dict(zip(jobs, pool.map(look, jobs)))
    for law in laws:
        for start in forecast.STARTS:
            for t in forecast.SIZES:
                n, count, size, k, chance = zip(*(rows[law, t, s, start] for s in SEEDS))
                mid = statistics.median
                print(f"{law}  {'32 founders' if start else 'ring':<11}  {t:6,}  {mid(n):6,.0f}   {mid(count):5.0f} {str(count):<14}   {mid(chance):8.0f}   {mid(size):12.0f}   {mid(k):15.0f}")
