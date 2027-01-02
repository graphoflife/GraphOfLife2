"""T23 and T24: how does a large space pinch? Its narrowest place is read again and again while it lives.

    python3.12 lab/necks.py play [WORKERS]   plays what is missing, one line for each world in notebook/data/necks.jsonl
    python3.12 lab/necks.py                  reads what there is
    python3.12 lab/necks.py three [WORKERS]  births and deaths by the distance from the narrowest place, in three large worlds (prediction 96)
    python3.12 lab/necks.py told             what that found
    python3.12 lab/necks.py lives            how many agents, and how fast they are replaced, in turn and all at once
    python3.12 lab/necks.py known            does the measure know the answer where we know it?

The law is that of T22 in lab/spaces.py: both rules, bad luck in 30% of all steps.

A cut parts the agents into two sides. In a round space a side of m agents has a border of about m^(2/3) links, times a number that hangs on how
the agents are linked. `tight` is the border of the best cut that we find, divided by m^(2/3), where m is the smaller side. A round space keeps the
same value at every size, and a neck makes it small. Only sides of at least 50 agents count.
"""
import json, os, statistics, subprocess, sys
from concurrent.futures import ProcessPoolExecutor, as_completed
import numpy as np
import space, spaces, worlds

STORE = f"{worlds.ROOT}/notebook/data/necks.jsonl"
NEAR = f"{worlds.ROOT}/notebook/data/necks-near.json"
LEAST = 50
# A cut this tight is a neck. Round spaces have 9 to 12 in this law.
NECK = 2.0
# What is changed in the law, the seeds, and until when a world is read, every 200 steps.
AT_ONCE = ";birth_turns=together;death_turns=together"
KINDS = {
    "131,072 tokens": (";tokens=131072", range(501, 507), 48000),
    "262,144 tokens": (";tokens=262144", range(501, 507), 48000),
    "524,288 tokens": (";tokens=524288", range(501, 507), 48000),
    "1,048,576 tokens": (";tokens=1048576", range(501, 507), 32000),
    "1,048,576, all at once": (f";tokens=1048576{AT_ONCE}", range(501, 504), 32000),
    "2,097,152 tokens": (";tokens=2097152", range(501, 504), 32000),
    # T24: all at once, and so long that agents were replaced as often as in the worlds above.
    "T24, 1,048,576 at once": (f";tokens=1048576{AT_ONCE}", range(501, 510), 96000),
    "T24, 524,288 at once": (f";tokens=524288{AT_ONCE}", range(501, 507), 96000),
    "T24, 262,144 at once": (f";tokens=262144{AT_ONCE}", range(501, 507), 96000),
}
EVERY = 200


def slow_waves(net, luck, many=2, turns=40, each=40):
    """The slowest waves on the network. Who swings together hangs together, so a neck lies where such a wave changes its sign."""
    of, to, root = net.of, net.to, np.sqrt(net.degree)
    still = root / np.linalg.norm(root)
    x = luck.normal(size=(many, net.n))

    def spread(v): return (v + np.bincount(of, weights=(v / root)[to], minlength=net.n) / root) / 2
    for _ in range(turns):
        for k in range(many):
            for _ in range(each): x[k] = spread(x[k])
            x[k] -= (x[k] @ still) * still
            for j in range(k): x[k] -= (x[k] @ x[j]) * x[j]
            x[k] /= np.linalg.norm(x[k])
    return x / root


def tightest(net, luck, starts=6):
    """The best cut of all sweeps: along the slow waves, and by the distance from some agents. Gives its value, its links, its smaller side, and who is on it."""
    waves = list(slow_waves(net, luck))
    waves += [waves[0] + waves[1], waves[0] - waves[1]]
    orders = waves + [net.shells(r)[1] + luck.random(net.n) * 0.01 for r in [int(np.argmin(waves[0])), int(np.argmax(waves[0])), *luck.choice(net.n, starts, replace=False)]]
    side = np.minimum(np.arange(1, net.n + 1), net.n - np.arange(1, net.n + 1))
    best = None
    for x in orders:
        order = np.argsort(x, kind="stable")
        place = np.empty(net.n, int)
        place[order] = np.arange(net.n)
        ends = np.sort(place[net.links], axis=1)
        over = np.cumsum(np.bincount(ends[:, 0], minlength=net.n) - np.bincount(ends[:, 1], minlength=net.n))
        value = np.where(side >= LEAST, over / np.maximum(side, 1) ** (2 / 3), np.inf)
        k = int(np.argmin(value))
        if best is None or value[k] < best[0]: best = (float(value[k]), int(over[k]), int(side[k]), order[:k + 1] if k + 1 <= net.n // 2 else order[k + 1:])
    return best


def moments(lines):
    """The step, the names of all agents and their links by place in that list, for every moment that `life whole` writes down."""
    step, some = None, []

    def told():
        who = [l[0] for l in some]
        place = {name: k for k, name in enumerate(who)}
        return step, who, np.array([(k, place[j]) for k, l in enumerate(some) for j in l[2:] if k < place[j]]).reshape(-1, 2)
    for line in lines:
        if line.startswith("step"):
            if some: yield told()
            step, some = int(line.split()[1]), []
        else: some.append(line.split())
    if some: yield told()


def sphere(n, luck, reach=1.0):
    """A round space that we know: points all over a sphere in four dimensions, each linked with those near it, some 14 links for each agent."""
    x = luck.normal(size=(n, 4))
    x /= np.linalg.norm(x, axis=1)[:, None]
    near = x @ x.T
    far = np.partition(near, -15, axis=1)[:, -15].mean()
    a, b = np.nonzero(np.triu(near > far, 1))
    return np.stack([a, b], axis=1), x


def known():
    """Round spaces of several sizes have one value. Two of them that share a place of a known width are found at just that place."""
    luck = np.random.default_rng(5)
    for n in (900, 1800, 3600, 7200):
        links, _ = sphere(n, luck)
        v, cut, side, _ = tightest(space.Net(links), luck)
        print(f"round, {n} agents: tight {v:.2f} ({cut} links, smaller side {side})")
    for a, b, wide in ((1800, 1800, 20), (1800, 1800, 200), (5000, 1000, 20), (5000, 300, 60)):
        (one, x), (two, y) = sphere(a, luck), sphere(b, luck)
        # The agents at one end of each are linked across.
        p, q = np.argsort(x[:, 0])[:wide // 3 + 2], np.argsort(y[:, 0])[:wide // 3 + 2]
        across = {(int(luck.choice(p)), a + int(luck.choice(q))) for _ in range(wide)}
        v, cut, side, _ = tightest(space.Net(np.concatenate([one, two + a, list(across)])), luck)
        print(f"{a} and {b} agents, joined by {len(across)} links: tight {v:.2f} ({cut} links, smaller side {side})")


def seen(law, start, until, every):
    """Plays a world and gives its moments."""
    with subprocess.Popen(["nice", "-n", "19", worlds.LIFE, "whole", law, *map(str, (start, until, every))], stdout=subprocess.PIPE, text=True) as p:
        yield from moments(p.stdout)
    if p.returncode: raise RuntimeError(f"{law} ended with {p.returncode}")


def watch(kind, law, until):
    """One world from its first look to its last: agents, links, and the tightest cut with its links and its smaller side. Its readings go to the Atlas."""
    luck, looks, told = np.random.default_rng(1), [], []

    def lines():
        with subprocess.Popen(["nice", "-n", "19", worlds.LIFE, "watch", law, str(until), str(EVERY)], stdout=subprocess.PIPE, text=True) as p:
            for line in p.stdout:
                if line.startswith("{"): told.append(json.loads(line))
                else: yield line
        if p.returncode: raise RuntimeError(f"{law} ended with {p.returncode}")
    for step, who, links in moments(lines()):
        net = space.Net(links)
        if net.n < 2 * LEAST: break
        value, cut, side, _ = tightest(net, luck)
        looks.append((step, net.n, len(net.links), round(value, 3), cut, side))
    else: worlds.keep(worlds.connect(), law, until, "T24" if kind.startswith("T24") else "T23", f"how a large space pinches, {kind}", told[:-1], told[-1])
    return {"kind": kind, "world": law, "until": until, "looks": looks}


def rows(): return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def play(workers):
    """Each worker is a process of its own. Only this one writes."""
    have = {(r["world"], r["until"]) for r in rows()}
    jobs = [(kind, worlds.life("name", f"{spaces.LAW}{spaces.BOTH};by_chance=0.3{change};seed={s}")[0], until) for kind, (change, seeds, until) in KINDS.items() for s in seeds]
    with ProcessPoolExecutor(workers) as pool:
        for done in as_completed([pool.submit(watch, *job) for job in jobs if job[1:] not in have]):
            with open(STORE, "a") as f: f.write(json.dumps(done.result()) + "\n")


def lives(kind, change):
    """Agents, and births for each 100 agents and step, over 100 steps of a young world."""
    law = worlds.life("name", f"{spaces.LAW}{spaces.BOTH};by_chance=0.3{change};seed=501")[0]
    old, born, seen_, steps = None, 0, 0, 0
    for _, who, _ in seen(law, 600, 700, 1):
        if old is not None: born, seen_, steps = born + len(set(who) - old), seen_ + len(who), steps + 1
        old = set(who)
    return f"{kind}: {seen_ / steps:.0f} agents, {100 * born / seen_:.2f} births for each 100 agents and step"


def first(looks, under): return next((l[0] for l in looks if l[3] < under), None)


def read():
    """Of each kind: how many worlds have a neck, when it came, how long the way there was, and the tightest place over time."""
    groups = {}
    for r in rows(): groups.setdefault(r["kind"], []).append(r)
    for kind, (_, _, until) in KINDS.items():
        some = sorted(groups.get(kind, []), key=lambda r: r["world"])
        print(f"\n{kind}: {sum(first(r['looks'], NECK) is not None for r in some)} of {len(some)} worlds have a neck before step {until}")
        for r in some:
            looks, neck = r["looks"], first(r["looks"], NECK)
            line = " ".join(f"{statistics.median(l[3] for l in looks[k:k + 20]):.1f}" for k in range(0, len(looks), 20))
            wide = max((l[0] for l in looks if l[3] > 8 and (neck is None or l[0] < neck)), default=None)
            after = f"neck at {neck}, {neck - wide if wide else '-'} steps after it was last over 8, later at most {max(l[3] for l in looks if l[0] >= neck):.1f}" if neck else "no neck"
            # Once under 4: does it come back over 8 before it is a neck?
            way, below = [], False
            for l in looks:
                if not below and l[3] < 4: below = True
                elif below and l[3] > 8: way.append("back"); below = False
                elif below and l[3] < NECK: way.append("neck"); break
            print(f"  {r['world'].rsplit('-', 1)[1]}  {statistics.median(l[1] for l in looks):>6.0f} agents, every 4,000 steps {line}   {after}; once under 4: {', '.join(way) or ('open' if below else 'never')}")


def near(law, step, until=(50, 200)):
    """Births and deaths by the distance from the tightest cut, counted over the first 50 and the first 200 steps. A child stands on the side where
    most of its neighbours do. Gives for both spans the births, the deaths and the agents seen at distance 0, 1, 2, 3, 4 and more."""
    side, old, count, told = None, {}, np.zeros((3, 6), int), {}
    for now, who, links in seen(law, step, step + until[-1], 1):
        net = space.Net(links)
        # An agent without a link is not in the lines, so names and places agree.
        if side is None:
            value, cut, small, on = tightest(net, np.random.default_rng(1))
            on, fresh = np.isin(np.arange(net.n), on), []
        else:
            on = np.array([side.get(w, -1.0) for w in who])
            fresh = np.flatnonzero(on < 0)
            for i in fresh:
                x = on[net.to[net.at[i]:net.at[i + 1]]]
                on[i] = len(x[x >= 0]) > 0 and x[x >= 0].mean() > 0.5
            on = on > 0
        far = np.full(net.n, 5)
        far[np.unique(net.links[on[net.links[:, 0]] != on[net.links[:, 1]]])] = 0
        for k in range(4):
            edge = np.unique(net.to[far[net.of] == k])
            far[edge[far[edge] == 5]] = k + 1
        here = set(who)
        np.add.at(count[0], far[fresh], 1)
        for w, f in old.items(): count[1, f] += w not in here
        np.add.at(count[2], far, 1)
        side, old = dict(zip(who, on.astype(float))), dict(zip(who, far))
        if now - step in until: told[now - step] = count.tolist()
    return {"world": law, "step": step, "tight": round(value, 2), "cut": cut, "side": small, "counts": told}


def compare(counts):
    """How much more often something happens within two links of the cut than farther away, in percent, and the error of that by luck alone."""
    for what, row in zip(("births", "deaths"), counts):
        a, b, m, n = sum(row[:3]), sum(row[3:]), sum(counts[2][:3]), sum(counts[2][3:])
        ratio = (a / m) / (b / n)
        yield what, a, b, 100 * (ratio - 1), 100 * ratio * (1 / a + 1 / b) ** 0.5


def three(workers):
    """Prediction 96: the first three seeds with 1,048,576 tokens, each from the look before its neck that is closest to 3."""
    jobs = []
    for r in sorted((r for r in rows() if r["kind"] == "1,048,576 tokens"), key=lambda r: r["world"])[:3]:
        before = [l for l in r["looks"] if l[0] < first(r["looks"], NECK)]
        jobs.append((r["world"], min(before, key=lambda l: abs(l[3] - 3))[0]))
    with ProcessPoolExecutor(workers) as pool: done = list(pool.map(near, *zip(*jobs)))
    with open(NEAR, "w") as f: json.dump(done, f, indent=1)
    told()


def told():
    """What `three` found."""
    done = json.load(open(NEAR))
    for r in done: print(f"{r['world']} at step {r['step']}: tight {r['tight']}, {r['cut']} links, smaller side {r['side']}")
    for span in done[0]["counts"]:
        for name, counts in [(r["world"].rsplit("-", 1)[1], r["counts"][span]) for r in done] + [("all", np.sum([r["counts"][span] for r in done], axis=0).tolist())]:
            print(f"  {span} steps, {name}: " + "; ".join(f"{what} near the cut {more:+.0f}% (by luck {luck:.0f}%), {a} against {b}" for what, a, b, more, luck in compare(counts)))


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else ""
    if what == "play": play(int(sys.argv[2]) if len(sys.argv) > 2 else 2)
    elif what == "lives":
        some = [(f"{t} tokens, {n}", f";tokens={t}{c}") for t in (262144, 524288, 1048576) for n, c in (("in turn", ""), ("all at once", AT_ONCE))]
        with ProcessPoolExecutor(3) as pool: print(*pool.map(lives, *zip(*some)), sep="\n")
    elif what == "known": known()
    elif what == "three": three(int(sys.argv[2]) if len(sys.argv) > 2 else 2)
    elif what == "told": told()
    else: read()
