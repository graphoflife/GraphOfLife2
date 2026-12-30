"""The scales of the distance between two shapes (`apart` in engine/src/shape.rs).

    python3.12 lab/shape_scales.py            measures the units and shows them beside those in use
    python3.12 lab/shape_scales.py write      and writes them into engine/src/shape.rs (build again after it)
    python3.12 lab/shape_scales.py size       how much each number moves when the same kind of network is 16 times larger

How the units are found. Three sets are measured:

- networks whose answer is known: 18 kinds, with about 1,000 and about 4,000 nodes, three seeds each,
- the 32 worlds of the page Compare, played for 512 steps, two seeds each,
- the same worlds with X 4, where links vanish with the dead and all pieces live on. They fall into many pieces,
  so they are used for `alone`, `pieces` and `largest` alone.

Each number is put on its scale first: how many times larger, or the plain difference (`Scale` in shape.rs).
`kinds` is the mean difference between two different kinds of one size (or two different worlds),
`seeds` the mean difference between two seeds of the same kind. The unit is **kinds + 4 x seeds**, from the set where it is largest.
So a number that is mostly luck gets a large unit and counts little, and 1 is about the mean distance of two kinds.
What is added before counting times, and the weights, are chosen by hand: numbers that say nearly the same share a weight.
"""
import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from itertools import combinations
from pathlib import Path

import numpy as np

from space import grid, scattered

ROOT = Path(__file__).resolve().parent.parent
GOL2 = ROOT / "engine/target/release/gol2"
MARKS = [f"spread_{2 ** k}" for k in range(17)]


def gol2(*args, links=None):
    given = None if links is None else "\n".join(f"{a} {b}" for a, b in links)
    return subprocess.run(["nice", "-n", "19", GOL2, *map(str, args)], input=given, capture_output=True, text=True, check=True).stdout


def shape(*args, links=None):
    return json.loads(gol2("shape", *args, links=links))


def mixed(links, seed):
    """The same network with other numbers for its nodes."""
    links = np.asarray(links)
    return np.random.default_rng(seed).permutation(links.max() + 1)[links]


def regular(n, each, seed):
    """Everybody has as many links, dealt by chance; the few double ones fall away."""
    luck = np.random.default_rng(seed)
    pairs = luck.permutation(np.repeat(np.arange(n), each)).reshape(-1, 2)
    return pairs[pairs[:, 0] != pairs[:, 1]]


def tree(n, seed):
    luck = np.random.default_rng(seed)
    return [(i, int(luck.integers(0, i))) for i in range(1, n)]


def crossed(n, share, seed):
    """A ring where everybody knows the two next on each side, and some links go anywhere."""
    luck, links = np.random.default_rng(seed), np.concatenate([[(i, (i + k) % n) for i in range(n)] for k in (1, 2)])
    away = luck.random(len(links)) < share
    links[away, 1] = luck.integers(0, n, away.sum())
    return links[links[:, 0] != links[:, 1]]


def kinds(large, seed):
    """Name and links, or the arguments of `gol2 shape known`. About 1,000 nodes, or 4,000."""
    n, depth = (4096, 6) if large else (1024, 5)
    yield "line", mixed(grid(n, 1), seed)
    yield "grid of 2", mixed(grid(2 ** depth, 2), seed)
    yield "grid of 3", mixed(grid(16 if large else 10, 3), seed)
    yield "regular 4", regular(n, 4, seed)
    yield "regular 8", regular(n, 8, seed)
    yield "tree", tree(n, seed)
    yield "ring with shortcuts", crossed(n, 0.05, seed)
    for d, links in ((2, 4), (2, 8), (3, 5), (3, 10)):
        room = {2: np.pi, 3: 4.18879}[d]
        yield f"scattered in {d}, {links} links", scattered(n, d, (2 * links / n / room) ** (1 / d), seed)
    for known in ("random", "hubs", "holes", "regions", "nested"):
        yield known, ("known", known, depth, seed)
    yield "torn", ("known", "torn", depth, seed, 600)
    yield "torn more", ("known", "torn", depth, seed, 530)


def read(what):
    return shape(*what) if isinstance(what, tuple) else shape(links=what)


def worlds():
    return json.loads((ROOT / "site/data/compare.json").read_text())["worlds"]


def table():
    return [json.loads(line) for line in gol2("shape-names").splitlines()]


def gap(row, a, b):
    """The difference of two shapes in one number, on its scale: the same as in `apart`, before it is divided by the unit."""
    if row["name"] == "spread":
        return float(np.abs(np.cumsum([a[m] - b[m] for m in MARKS])).sum())
    x, y = a[row["name"]], b[row["name"]]
    if row["compared"] == "times":
        x, y = (np.log(max(v + row["added"], 1e-9)) for v in (x, y))
    return abs(x - y)


def apart(rows, a, b):
    rows = [r for r in rows if r["compared"] != "told"]
    return sum(gap(r, a, b) / r["unit"] * r["weight"] for r in rows) / sum(r["weight"] for r in rows)


def pairs(group):
    """Pairs of one kind and pairs of two kinds. `group` holds the shapes of each kind."""
    same = [p for shapes in group.values() for p in combinations(shapes, 2)]
    other = [(a, b) for one, two in combinations(group.values(), 2) for a, b in zip(one, two)]
    return same, other


def measured(pool):
    """The groups in which pairs are formed: known networks of each size, and worlds."""
    seeds, jobs = (1, 2, 3), []
    for large in (False, True):
        jobs += [((large, name), what) for seed in seeds for name, what in kinds(large, seed)]
    for world in worlds():
        for group, change in (("worlds", ""), ("in pieces", "-X4")):
            jobs += [((group, world), (gol2("name", f"{world}{change}-S{seed}").strip(), 512)) for seed in (1, 2)]
    groups = {}
    for (group, name), r in zip([j[0] for j in jobs], pool.map(read, [j[1] for j in jobs])):
        if group == "in pieces" or r["nodes"] * r["largest"] >= 100:
            groups.setdefault(group, {}).setdefault(name, []).append(r)
    return groups


def units(rows, groups):
    known = [pairs(groups[large]) for large in (False, True)]
    sets = {"known": (known[0][0] + known[1][0], known[0][1] + known[1][1]), "worlds": pairs(groups["worlds"]), "in pieces": pairs(groups["in pieces"])}
    print(f"{'':<18}" + "".join(f"{s + ': seeds':>18}{'kinds':>8}" for s in sets) + f"{'unit':>9}{'in use':>9}")
    out = {}
    for r in rows:
        if r["compared"] == "told":
            continue
        used = [s for s in sets if s != "in pieces" or r["name"] in ("alone", "pieces", "largest")]
        found = {s: [float(np.mean([gap(r, a, b) for a, b in p])) for p in sets[s]] for s in used}
        out[r["name"]] = float(f"{max(kind + 4 * seed for seed, kind in found.values()):.2g}")
        print(f"{r['name']:<18}" + "".join(f"{found[s][0]:>18.3f}{found[s][1]:>8.3f}" if s in found else " " * 26 for s in sets) + f"{out[r['name']]:>9}{r['unit']:>9}")
    return out


def judged(rows, groups):
    """How well the distance tells kinds from seeds."""
    for group, title in ((False, "known, 1,000 nodes"), (True, "known, 4,000 nodes"), ("worlds", "worlds")):
        g = groups[group]
        same, other = ([apart(rows, a, b) for a, b in p] for p in pairs(g))
        # For each network: does its nearest other one come from the same kind?
        flat = [(name, r) for name, rs in g.items() for r in rs]
        hits = 0
        for i, (name, r) in enumerate(flat):
            near = min((apart(rows, r, q), other_name) for j, (other_name, q) in enumerate(flat) if j != i)
            hits += near[1] == name
        print(f"{title}: two seeds {np.median(same):.3f} (at most {max(same):.3f}), two kinds {np.median(other):.3f} (at least {min(other):.3f}), nearest is of the same kind {hits} of {len(flat)}")
        closest = sorted((np.mean([apart(rows, a, b) for a in g[x] for b in g[y]]), x, y) for x, y in combinations(g, 2))[:4]
        print("   closest kinds:", "; ".join(f"{x} and {y} {d:.3f}" for d, x, y in closest))


def write(new):
    path = ROOT / "engine/src/shape.rs"
    text = path.read_text()
    for name, unit in new.items():
        text, n = re.subn(rf'(row\("{name}", (?:Plain|Times\([\d.]+\)), )[\d.]+', rf"\g<1>{unit}", text)
        assert n == 1, name
    path.write_text(text)


def size(pool):
    small, large = ({name: r for (name, _), r in zip(todo, pool.map(read, [w for _, w in todo]))} for todo in
                    [[("line", grid(1024, 1)), ("grid of 2", grid(32, 2)), ("grid of 3", grid(10, 3)), ("regular 4", regular(1024, 4, 1)), ("tree", tree(1024, 1)), ("holes", ("known", "holes", 5, 1)), ("hubs", ("known", "hubs", 5, 1)), ("scattered in 2", scattered(1024, 2, (8 / 1024 / np.pi) ** 0.5))],
                     [("line", grid(16384, 1)), ("grid of 2", grid(128, 2)), ("grid of 3", grid(25, 3)), ("regular 4", regular(16384, 4, 1)), ("tree", tree(16384, 1)), ("holes", ("known", "holes", 7, 1)), ("hubs", ("known", "hubs", 7, 1)), ("scattered in 2", scattered(16384, 2, (8 / 16384 / np.pi) ** 0.5))]])
    rows = [r for r in table() if r["compared"] != "told"]
    print("in units:         " + "".join(f"{name:>16}" for name in small) + "\n" + "\n".join(f"{r['name']:<18}" + "".join(f"{gap(r, small[k], large[k]) / r['unit']:>16.2f}" for k in small) for r in rows))
    print(f"{'apart':<18}" + "".join(f"{apart(rows, small[k], large[k]):>16.2f}" for k in small))


if __name__ == "__main__":
    with ThreadPoolExecutor(2) as pool:
        if "size" in sys.argv:
            size(pool)
            sys.exit()
        groups, rows = measured(pool), table()
    new = units(rows, groups)
    judged([{**r, "unit": new.get(r["name"], 1)} for r in rows], groups)
    if "write" in sys.argv:
        write(new)
