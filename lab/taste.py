"""Branch O: what do the worlds the author likes have in common?

    python3.12 lab/taste.py           reads the choices: the pattern, and how the new worlds of the second round did
    python3.12 lab/taste.py draw      draws laws from the atlas for a second round: with a few loops, and others to compare. Done once
    python3.12 lab/design.py taste    asks for one small world of each, to see that it lives
    python3.12 lab/taste.py keep      makes the second round: new worlds of both kinds, and the worlds liked best in the first

A world's liking is the average over its meetings: 1 for better, 0.75 slightly better, 0.5 equally good, 0.25 slightly
worse, 0 worse, and 0 for both worlds when neither was liked.
"""
import collections, json, sys
import numpy as np
import atlas, beauty, forecast
from number import TRIALS, bare, beside, digit, nine

ASIDE = {"step", "all_agents", "tokens"}
KINDS = ("a few loops", "a pure tree", "more loops")
# How many laws are drawn, and how many of their worlds take part, for each kind; and how many of the first round stay.
DRAWN, KEPT, STAY = {"a few loops": 32, "a pure tree": 10, "more loops": 10}, {"a few loops": 14, "a pure tree": 5, "more loops": 5}, 8


def kind(r):
    """The liked worlds of the first round lay in the middle: neither trees nor dense."""
    if r.get("in_core", 0) < 0.1:
        return "a pure tree"
    return "a few loops" if r["links_per_agent"] <= 1.15 and r["in_core"] <= 0.65 else "more loops"


def meetings(votes):
    """Every vote as two: (which vote, world, how well it did)."""
    out = []
    for i, v in enumerate(votes):
        win = beauty.WIN.get(v["said"])
        out += [(i, v["left"], 0 if win is None else win), (i, v["right"], 0 if win is None else 1 - win)]
    return out


def liking(met):
    of = collections.defaultdict(list)
    for _, world, got in met:
        of[world].append(got)
    return {w: float(np.mean(g)) for w, g in of.items()}


def ranks(v):
    v = np.asarray(v, float)
    return np.array([(v < x).sum() + ((v == x).sum() + 1) / 2 for x in v])


def alike(a, b):
    a, b = ranks(a), ranks(b)
    return 0.0 if a.std() == 0 or b.std() == 0 else float(np.corrcoef(a, b)[0, 1])


def steady(votes, tries=400):
    """Do half of the choices foresee the other half? The rank correlation of the likings from both halves."""
    chance, got = np.random.default_rng(1), []
    for _ in range(tries):
        half = chance.permutation(len(votes)) < len(votes) // 2
        met = meetings(votes)
        a, b = (liking([m for m in met if half[m[0]] == side]) for side in (True, False))
        both = [w for w in a if w in b]
        got.append(alike([a[w] for w in both], [b[w] for w in both]))
    return float(np.mean(got))


def readings(db, worlds):
    out = {}
    for w in worlds:
        row = db.execute("select readings from runs where address=? and steps=? and state='done'", (w, beauty.STEPS)).fetchone()
        if row:
            out[w] = json.loads(row[0])
    return out


def draw():
    chosen, pools = json.load(open(beauty.CHOSEN)), {k: collections.defaultdict(dict) for k in KINDS}
    old = {law for laws in chosen["drawn"].values() for law in laws}
    for row in atlas.connect().execute("select address, steps, readings from runs where state='done' and ending!='dead' and steps>=1024 and tokens in (4096,16384) order by steps"):
        law = bare(row["address"])
        r = json.loads(row["readings"])
        if digit(law, "X") != "2" and law not in old and not beside(row["address"], *TRIALS) and beauty.busy(r, row["steps"]):
            pools[kind(r)][digit(law, "C")][law] = r
    chosen["second"] = {}
    for k, of in pools.items():
        # Contests with few such laws give all they have, the others share the rest.
        laws, left = [], DRAWN[k]
        for i, c in enumerate(sorted(of, key=lambda c: len(of[c]))):
            part = beauty.spread(of[c], left // (len(of) - i))
            laws, left = laws + part, left - len(part)
        chosen["second"][k] = laws
        print(k, {c: len(p) for c, p in of.items()}, "drawn", len(laws))
    json.dump(chosen, open(beauty.CHOSEN, "w"), indent=0)


def wanted():
    for laws in json.load(open(beauty.CHOSEN))["second"].values():
        for law in laws:
            yield beauty.TOKENS, forecast.address(law, beauty.TOKENS, beauty.SEED, "-Rf32"), beauty.STEPS


def keep():
    chosen, db = json.load(open(beauty.CHOSEN)), atlas.connect()
    # The kind is judged again: the small world counts, not the one in the atlas.
    pools = collections.defaultdict(dict)
    for a, r in readings(db, [a for _, a, _ in wanted()]).items():
        if beauty.busy(r, beauty.STEPS):
            pools[kind(r)][a] = r
    like = liking(meetings(atlas.votes(db)))
    chosen["first"] = chosen.get("first", chosen["worlds"])
    stay = sorted((w for w in like if w in chosen["first"]), key=lambda w: -like[w])[:STAY]
    fresh = [a for k in KINDS for a in beauty.spread(pools[k], KEPT[k])]
    print({k: f"{min(len(pools[k]), KEPT[k])} of {len(pools[k])}" for k in KINDS}, "and", len(stay), "of the first round")
    # In the order of their numbers, so that the list does not say who is who.
    chosen["worlds"] = sorted(stay + fresh)
    json.dump(chosen, open(beauty.CHOSEN, "w"), indent=0)


def kinds(like, seen, title):
    print(title)
    for k in KINDS:
        v = [like[w] for w in like if kind(seen[w]) == k]
        print(f"  {k:<12} {np.mean(v):.2f} on average, {sum(x >= 0.5 for x in v)} of {len(v)} worlds at 0.5 or more" if v else f"  {k:<12} no world yet")


def read():
    db = atlas.connect()
    everything, first = atlas.votes(db), set(json.load(open(beauty.CHOSEN)).get("first", []))
    # The first round found the pattern. The new worlds of the second one test it.
    votes = [v for v in everything if not first or {v["left"], v["right"]} <= first]
    new = liking([m for m in meetings(everything) if first and m[1] not in first])
    like = liking(meetings(votes))
    shown = collections.Counter(w for _, w, _ in meetings(votes))
    worlds = sorted(like, key=lambda w: -like[w])
    seen = readings(db, [*worlds, *new])
    print(f"{len(votes)} choices, {len(worlds)} worlds\nhalf of the choices against the other half: {steady(votes):.2f}\n")
    keys = ("agents", "links_per_agent", "in_core", "clustering", "distance", "dimension", "top_hub", "gini", "births", "life_kinds")
    print("liked  shown  law        " + " ".join(f"{k[:9]:>9}" for k in keys))
    for w in worlds:
        print(f"{like[w]:5.2f}  {shown[w]:5}  {bare(w)}  " + " ".join(f"{seen[w].get(k) or 0:9.3g}" for k in keys))

    kinds(like, seen, "\nfirst round: how much each kind of world was liked")
    if new:
        kinds(new, seen, f"second round, new worlds only, {len(everything) - len(votes)} choices")
    seen = {w: seen[w] for w in worlds}
    y = np.array([like[w] for w in worlds])
    names = sorted({k for r in seen.values() for k, x in r.items() if isinstance(x, (int, float))} - ASIDE)
    table = {k: [seen[w].get(k) or 0 for w in worlds] for k in names}
    table = {k: ranks(v) for k, v in table.items() if len(set(v)) > 4}
    fit = {k: alike(v, y) for k, v in table.items()}
    # How far the best of so many readings gets by luck: the likings dealt out again.
    chance = np.random.default_rng(1)
    X = np.array(list(table.values()))
    X = (X - X.mean(1, keepdims=True)) / X.std(1, keepdims=True)
    r = ranks(y)
    r = (r - r.mean()) / r.std()
    luck = np.percentile([np.abs(X @ chance.permutation(r) / len(r)).max() for _ in range(2000)], 95)
    print(f"\nrank correlation with being liked, {len(fit)} readings; by luck the best one gets to {luck:.2f} once in 20 times")
    for k, c in sorted(fit.items(), key=lambda x: -abs(x[1]))[:16]:
        print(f"  {k:<22} {c:+.2f}{'  *' if abs(c) >= luck else ''}")

    print("\nliking by digit of the law (worlds)")
    for i, q in enumerate("CDFPBHXLK"):
        of = collections.defaultdict(list)
        for w in worlds:
            of[nine(w)[i]].append(like[w])
        print(f"  {q}  " + "   ".join(f"{d}: {np.mean(v):.2f} ({len(v)})" for d, v in sorted(of.items())))


if __name__ == "__main__":
    {"draw": draw, "keep": keep}.get(sys.argv[-1], read)()
