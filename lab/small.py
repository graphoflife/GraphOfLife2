"""U2: how small and how short may a world be and still put the rules in the right order?

    python3.12 lab/small.py choose           draws the worlds and writes them to notebook/data/fresh-sizes-chosen.json. Done once
    python3.12 lab/small.py play [workers]   plays them, one line for each world in notebook/data/fresh-sizes.jsonl
    python3.12 lab/small.py                  reads what there is
"""
import json, random, statistics, sys
import fresh, healthy
from first import ranks

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-sizes{x}" for x in ("-chosen.json", ".jsonl"))
SIZES, STEPS, SHORT, WORLDS, BRAINS, PATIENCE = (1024, 4096, 16384), 4096, 1024, 100, 40, 7200


def choose():
    luck, options, chosen, brains = random.Random(1003), healthy.options(), [], 0
    while len(chosen) < WORLDS:
        world, seed = fresh.draw(luck, options, False), 6000 + len(chosen)
        size = lambda tokens, seed, more="": healthy.name(f"{world};total_tokens={tokens},seed={seed}{more}")
        ways = {str(t): size(t, seed) for t in SIZES} | {"4096 again": size(4096, seed + 500)}
        if healthy.parts(world)["minds"] == "brain" and brains < BRAINS:
            brains += 1
            ways |= {"large": size(16384, seed, f",hidden_layers={fresh.LARGE}"), "small again": size(16384, seed + 500)}
        assert None not in ways.values(), world
        chosen.append(ways)
    json.dump(chosen, open(CHOSEN, "w"), indent=0)
    print(len(chosen), "worlds,", brains, "of them also with a large brain")


def jobs():
    chosen = json.load(open(CHOSEN))
    return [(k, a, SHORT if k in ("large", "small again") else STEPS) for ways in chosen for k, a in ways.items()]


def at(row, step=None):
    """What a world reads at a step, or nothing if it does not live there."""
    if row is None or row["end"] == "too slow":
        return None
    r = row["readings"] if step is None else row["before"].get(str(step), {})
    return r if (row["end"] == "asked" or step is not None) and r.get("agents", 0) >= 50 else None


def alike(pairs):
    a, b = zip(*pairs)
    return statistics.correlation(ranks(a), ranks(b)) if len(set(a)) > 1 and len(set(b)) > 1 else 0.0


def read():
    seen = {(r["address"], r["steps"]): r for r in fresh.rows(STORE)}
    worlds = [{k: seen.get((a, SHORT if k in ("large", "small again") else STEPS)) for k, a in ways.items()} for ways in json.load(open(CHOSEN))]
    whole = [w for w in worlds if all(w[k] for k in ("1024", "4096", "4096 again", "16384"))]
    print(f"{len(whole)} of {len(worlds)} worlds are played in all sizes, " + str(sum(w[k]["end"] == "too slow" for w in whole for k in ("1024", "4096", "4096 again", "16384"))) + " runs were too slow")
    for k in ("1024", "4096", "4096 again", "16384"):
        print(f"  {k:>10} tokens: {sum(at(w[k]) is not None for w in whole):3} live, {statistics.median(w[k]['seconds'] for w in whole):8.1f} s in the middle, {sum(w[k]['seconds'] for w in whole) / 3600:6.2f} h in all")
    tests = {"1,024 tokens": lambda w: (at(w["1024"]), at(w["16384"])), "4,096 tokens": lambda w: (at(w["4096"]), at(w["16384"])), "by luck": lambda w: (at(w["4096"]), at(w["4096 again"])),
             "1,024 steps": lambda w: (at(w["4096"], SHORT), at(w["4096"])), "the same, large": lambda w: (at(w["16384"], SHORT), at(w["16384"]))}
    found = {}
    for name, two in tests.items():
        both = [p for p in map(two, whole) if all(p)]
        found[name] = (len(both), [alike([(a.get(key) or 0, b.get(key) or 0) for a, b in both]) for key in fresh.READ] if len(both) >= 10 else [])
    print(f"\n{'alike, from 0 to 1':<30}" + "".join(f"{n:>17}" for n in found) + "\n" + f"{'worlds that live in both':<30}" + "".join(f"{v[0]:>17}" for v in found.values()))
    for i, label in enumerate(fresh.READ.values()):
        print(f"{label:<30}" + "".join(f"{v[1][i]:>17.2f}" if v[1] else f"{'':>17}" for v in found.values()))
    can = [i for i, x in enumerate(found["by luck"][1]) if x >= 0.8]
    print(f"{f'0.8 or more, of {len(can)} that can judge':<30}" + "".join(f"{sum(v[1][i] >= 0.8 for i in can) if v[1] else '':>17}" for v in found.values()))
    three = [{"large": w["large"], "small again": w["small again"], "small": {**w["16384"], "readings": at(w["16384"], SHORT) or {}, "end": "asked"}} for w in worlds if w.get("large") and w.get("small again") and w["16384"]]
    print("\nLarge brains with 16,384 tokens, step 1,024:")
    fresh.compare(three, "large")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": fresh.run(jobs(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE, (SHORT,))
    else: {"choose": choose, "read": read}[what]()
