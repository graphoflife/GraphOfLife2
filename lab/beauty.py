"""Branch O: which simple worlds look alive and beautiful? The author says, two at a time, on the page Compare.

    python3.12 lab/beauty.py choose   draws laws whose worlds stay busy, of every kind of contest, and writes them to notebook/data/beauty.json. Done once
    python3.12 lab/design.py beauty   asks for one small world of each, from 32 founders, to see that it lives
    python3.12 lab/beauty.py keep     keeps those that live and are busy: the worlds of the tournament
    python3.12 lab/beauty.py          reads the choices: who leads, and what the preferred worlds have more of
"""
import collections, json, math, os, sys
import atlas, forecast
from number import TRIALS, bare, beside, digit

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHOSEN = f"{HERE}/notebook/data/beauty.json"
TOKENS, STEPS, SEED, EACH, KEPT = 4096, 2048, 1, 30, 10
# For comparison: the original law, whose rule for broken pieces no agent could follow, and the healthy law with and without two trades.
GUESTS = ("C3D2F1P2-B1H3-X2-L2K2-M4-R0f32-T4096-S1", "C4w7F3P2-B0H4-X3-L0K0-M3-R0f32-T4096-S1", "C4w7y6F3P2-B0H4-X3-L0K0-M3-R0f32-T4096-S1")
# What makes two worlds look different.
LOOKS = {"agents": 1, "links_per_agent": 1, "births": 1, "distance": 1, "clustering": 0, "dimension": 0, "gini": 0, "in_core": 0}
SAY = {"life_kinds": "kinds of lives", "strategies": "kinds of mind", "births": "births", "gini": "inequality", "agents": "agents", "links_per_agent": "links per agent",
       "clustering": "clustering", "distance": "distance", "dimension": "dimension"}


def busy(r, steps):
    """It lives, nobody is linked with everybody, and agents live for a while and then make room for others:
    not so fast that the picture flickers, and not so slowly that it stands still."""
    return (100 <= r.get("agents", 0) and 0.002 <= r["births"] <= 0.08 and 8 <= r["median_age"] <= 0.6 * steps and r["top_hub"] <= 0.15)


def spread(pool, n):
    """n of them, each as unlike the ones before as possible. `pool`: name to readings."""
    names = sorted(pool)
    rows = [[math.log(max(pool[k].get(x) or 0, 1e-4)) if log else pool[k].get(x) or 0 for x, log in LOOKS.items()] for k in names]
    for i in range(len(LOOKS)):
        v = [r[i] for r in rows]
        mid, wide = sum(v) / len(v), (sum((a - sum(v) / len(v)) ** 2 for a in v) / len(v)) ** 0.5 or 1
        for r in rows:
            # Nobody is chosen only for being far off in a single reading.
            r[i] = max(-2, min(2, (r[i] - mid) / wide))
    far = [sum(a * a for a in r) for r in rows]
    out = []
    while len(out) < min(n, len(names)):
        k = min(range(len(names)), key=far.__getitem__) if not out else max(range(len(names)), key=far.__getitem__)
        if not out:
            far = [math.inf] * len(names)
        out.append(names[k])
        far = [min(f, sum((a - b) ** 2 for a, b in zip(r, rows[k]))) for f, r in zip(far, rows)]
        far[k] = -1
    return out


def choose():
    kinds = collections.defaultdict(dict)
    for row in atlas.connect().execute("select address, steps, readings from runs where state='done' and ending!='dead' and steps>=1024 and tokens in (4096,16384) order by steps"):
        law = bare(row["address"])
        r = json.loads(row["readings"])
        # Only rules that agents can follow, and no trials.
        if digit(law, "X") != "2" and not beside(row["address"], *TRIALS) and busy(r, row["steps"]):
            kinds[digit(law, "C")][law] = r
    drawn = {c: spread(pool, EACH) for c, pool in sorted(kinds.items())}
    json.dump({"drawn": drawn}, open(CHOSEN, "w"), indent=0)
    print({c: f"{len(drawn[c])} of {len(pool)}" for c, pool in kinds.items()})


def wanted():
    for laws in json.load(open(CHOSEN))["drawn"].values():
        for law in laws:
            yield TOKENS, forecast.address(law, TOKENS, SEED, "-Rf32"), STEPS
    for address in GUESTS:
        yield TOKENS, address, STEPS


def keep():
    chosen, db = json.load(open(CHOSEN)), atlas.connect()
    seen = {r["address"]: json.loads(r["readings"]) for r in db.execute("select address, readings from runs where state='done' and steps=? and tokens=?", (STEPS, TOKENS))}
    worlds = []
    for c, laws in chosen["drawn"].items():
        pool = {a: seen[a] for a in (forecast.address(law, TOKENS, SEED, "-Rf32") for law in laws) if a in seen and busy(seen[a], STEPS)}
        worlds += spread(pool, KEPT)
        print(f"contest {c}: {len(pool)} of {len(laws)} live and are busy")
    chosen["worlds"] = worlds + list(GUESTS)
    json.dump(chosen, open(CHOSEN, "w"), indent=0)
    print(len(chosen["worlds"]), "worlds in the tournament")


# How much of a win each answer is for the left world. With "neither" both lose against a world with 1,000 points. The same numbers as in site/js/page-compare.js.
WIN = {"left": 1, "slight-left": 0.75, "equal": 0.5, "slight-right": 0.25, "right": 0}


def ladder(votes):
    """Points as in chess: a win against a strong world counts for more."""
    points = collections.defaultdict(lambda: 1000.0)
    for v in votes:
        a, b, said = v["left"], v["right"], v["said"]
        if said not in WIN:
            for w in (a, b):
                points[w] -= 48 / (1 + 10 ** ((1000 - points[w]) / 400))
            continue
        hoped = 1 / (1 + 10 ** ((points[b] - points[a]) / 400))
        gain = 48 * (WIN[said] - hoped)
        points[a] += gain
        points[b] -= gain
    return dict(points)


def read():
    db = atlas.connect()
    votes = atlas.votes(db)
    print(len(votes), "choices:", dict(collections.Counter(v["said"] for v in votes)))
    for a, p in sorted(ladder(votes).items(), key=lambda x: -x[1])[:12]:
        print(f"{p:6.0f}  {a}")
    print("\nHow often the preferred world had more of it, of the choices where one was preferred: all of them, and the clear ones")
    preferred = [v for v in votes if WIN.get(v["said"], 0.5) != 0.5]
    for key, name in {**SAY, "lines": "lines of program"}.items():
        pairs = []
        for v in preferred:
            left, right = (v.get("seen", {}).get(side, {}).get(key) for side in ("left", "right"))
            if left is not None and right is not None and left != right:
                pairs.append(((left > right) == (WIN[v["said"]] > 0.5), v["said"] in ("left", "right")))
        if pairs:
            clear = [more for more, sure in pairs if sure]
            print(f"  {name:<18} {sum(more for more, _ in pairs):>3} of {len(pairs):<4} {sum(clear):>3} of {len(clear)}")


if __name__ == "__main__":
    {"choose": choose, "keep": keep}.get(sys.argv[-1], read)()
