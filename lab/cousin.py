"""The library of the cousin search, and two checks of it (`engine/src/cousin.rs`).

    python3.12 lab/cousin.py library [DRAWS]   grows graphs by chance rules at two sizes and writes engine/src/cousin/library.txt (build again after it)
    python3.12 lab/cousin.py hidden [ROUNDS]   40 graphs with hidden settings: how near does the search come?
    python3.12 lab/cousin.py worlds [ROUNDS]   networks of worlds: which have a good cousin, and which have none?

`hidden` compares the cousin with a second and third seed of the true settings. Nothing can come much nearer than these.
The hidden settings come from the page's own dice (`grow_any`), not from the dice of the library, and their seeds are never 1 to 3, which the search uses.
All results are printed, and the lines go to atlas/runs/cousin-*.jsonl, which is not committed.
"""
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

from shape_scales import apart

ROOT = Path(__file__).resolve().parent.parent
GOL2 = ROOT / "engine/target/release/gol2"
LIBRARY = ROOT / "engine/src/cousin/library.txt"
WORKERS = 2


def gol2(*args, given=None, timeout=None):
    return subprocess.run(["nice", "-n", "19", GOL2, *map(str, args)], input=given, capture_output=True, text=True, check=True, timeout=timeout).stdout


def library(draws):
    """Rules whose graphs look nearly like those of an earlier line are left out: at both sizes nearer than two seeds usually are."""
    each = 50
    with ThreadPoolExecutor(WORKERS) as pool:
        lines = "".join(pool.map(lambda k: gol2("cousin-library", k, each), range(0, draws, each))).splitlines()
    kept, places = [], []
    # Short rules first, so that of two alike the simpler one stays.
    for line in sorted(lines, key=lambda x: len(x.split("|")[0])):
        rows = [[int(v) for v in part.split()[1:]] for part in line.split("|")[1:]]
        place = np.concatenate([np.pad(r, (0, 41 - len(r)), mode="edge") for r in rows]) / 2000
        if not places or np.abs(np.array(places) - place).sum(1).min() > 0.03:
            kept.append(line)
            places.append(place)
    LIBRARY.write_text("\n".join(kept) + "\n")
    print(f"{draws} drawn, {len(lines)} made a graph, {len(kept)} are unlike each other: {LIBRARY.stat().st_size / 1e6:.2f} MB")


def network(*args, timeout=None):
    """The links as text, and lone nodes as lines of their own, so that they are not forgotten."""
    links = gol2(*args, timeout=timeout)
    if args[0] == "grow":
        facts = json.loads(gol2("grow", args[1], "facts"))["grown"]["facts"]
        links += "".join(f"{10 ** 9 + k}\n" for k in range(facts["lone"]))
    return links


def search(links, rounds):
    lines = [json.loads(line) for line in gol2("cousin", rounds, 1, given=links).splitlines()]
    # How far it had come after a tenth of the rounds.
    early = [x["distance"] for x in lines if x["round"] <= rounds / 10 and x["best"]]
    return {"early": early[-1] if early else None, **lines[-1]}


def told(r):
    worst = ", ".join(f"{w['name']} {w['target']:.3g} not {w['cousin']:.3g}" if w["target"] is not None else w["name"] for w in r["worst"][:3])
    return f"{r['cousin']:<8} {r['distance']:.3f} (early {r['early'] or 9:.3f}, seeds {r['seeds']:.3f}, random {r['random']:.3f}, twin {r['twin']:.3f})  {r['nodes']} nodes, {r['seconds']:.0f} s  {r['best']}  worst: {worst}"


def write(name, rows):
    path = ROOT / f"atlas/runs/cousin-{name}.jsonl"
    path.parent.mkdir(exist_ok=True)
    path.write_text("".join(json.dumps(r) + "\n" for r in rows))
    print(f"all numbers: {path}")


def hidden(rounds, count=40):
    rows = [json.loads(line) for line in gol2("shape-names").splitlines()]

    def one(k):
        # The luck of the dice and the hidden seed: far from those of the library and of the search.
        truth = gol2("grow-any", f"GN{(1000, 2000, 3000)[k % 3]}", 7_000_000 + k).strip()
        links = network("grow", truth, "links")
        there = json.loads(gol2("shape", given=links))
        # Some rules leave nearly nothing: too little to compare.
        if there["nodes"] < 100 or there["nodes"] * there["largest"] < 50:
            return None
        others = [json.loads(gol2("shape", given=network("grow", f"{truth},seed={2_000_000 + s}", "links"))) for s in (1, 2, 3)]
        return {"truth": truth, "true_seeds": float(np.mean([apart(rows, there, x) for x in others])), **search(links, rounds)}

    with ThreadPoolExecutor(WORKERS) as pool:
        found = [r for r in pool.map(one, range(count + 20)) if r][:count]
    assert len(found) == count, f"only {len(found)} graphs were large enough"
    for r in found:
        print(f"{r['truth']}\n   two seeds of it {r['true_seeds']:.3f}, cousin {told(r)}", flush=True)
    far, seeds = (np.array([r[k] for r in found]) for k in ("distance", "true_seeds"))
    print(f"{len(found)} hidden graphs, {rounds} rounds each. Two seeds of the true settings: median {np.median(seeds):.3f}. The cousin: median {np.median(far):.3f}, "
          f"after a tenth of the rounds {np.median([r['early'] or 9 for r in found]):.3f}. The nearer network of chance: {np.median([min(r['random'], r['twin']) for r in found]):.3f}")
    # A perfect pattern has no luck in it, so nothing is divided by the distance of its seeds.
    print(f"as near as two seeds or nearer: {(far <= seeds).sum()}, up to 0.01 farther: {(far <= seeds + 0.01).sum()}, more than 0.02 farther: {(far > seeds + 0.02).sum()}, the worst {np.max(far - seeds):.3f} farther")
    print("verdicts:", {v: sum(r["cousin"] == v for r in found) for v in ("good", "chance", "distant", "none", "pieces")})
    same = [sum(kind(r["truth"], q) == kind(r["best"], q) for r in found) for q in "PK"]
    print(f"the same answer to where the points are: {same[0]}, to who is linked: {same[1]}")
    write("hidden", found)


def kind(number, question):
    return next(piece[1] for piece in number[1:].split("-") if piece[0] == question)


def worlds(rounds, count=20, steps=1024):
    numbers = [(r["world"], "/".join(r["marks"])) for r in json.loads((ROOT / "lab/interesting.json").read_text())]
    numbers += [(w, "page Compare") for w in json.loads((ROOT / "site/data/compare.json").read_text())["worlds"]]

    def one(job):
        world, marks = job
        number = gol2("name", f"{world}-T4096").strip()
        try:
            links = network("links", number, steps, timeout=120)
        except subprocess.TimeoutExpired:
            return {"world": number, "left": "took more than two minutes to play"}
        if len(set(links.split())) < 100:
            return {"world": number, "left": "fewer than 100 agents"}
        return {"world": number, "marks": marks, **search(links, rounds)}

    found, left = [], []
    with ThreadPoolExecutor(WORKERS) as pool:
        # No more than needed: two at a time until there are enough.
        for at in range(0, len(numbers), WORKERS):
            for r in pool.map(one, numbers[at:at + WORKERS]):
                (left if "left" in r else found).append(r)
                print(r["world"], r.get("left") or f"[{r['marks']}]\n   {told(r)}", flush=True)
            if len(found) >= count:
                break
    print(f"{len(found)} worlds, {rounds} rounds each, {len(left)} left out. Verdicts:", {v: sum(r["cousin"] == v for r in found) for v in ("good", "chance", "distant", "none", "pieces")})
    print(f"distance: median {np.median([r['distance'] for r in found]):.3f}, two seeds of the cousin {np.median([r['seeds'] for r in found]):.3f}, the nearer network of chance {np.median([min(r['random'], r['twin']) for r in found]):.3f}")
    write("worlds", found + left)


if __name__ == "__main__":
    what, many = sys.argv[1], [int(x) for x in sys.argv[2:3]]
    {"library": library, "hidden": hidden, "worlds": worlds}[what](*many or [{"library": 6000}.get(what, 400)])
