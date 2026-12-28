"""U8: do the worlds that grew twice in U4 go on when they are larger and older?

    python3.12 lab/grown.py choose           writes the worlds to notebook/data/fresh-grown-chosen.json. Done once
    python3.12 lab/grown.py play [workers]   plays them, one line for each world in notebook/data/fresh-grown.jsonl
    python3.12 lab/grown.py                  reads what there is
"""
import json, os, random, statistics, sys
import bigger, fresh, healthy

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-grown{x}" for x in ("-chosen.json", ".jsonl"))
SIZES, STEPS, SEEDS, OTHERS, PATIENCE = (16384, 65536), 4096, tuple(range(4000, 10000, 1000)), 10, 10800


def choose():
    seen, chosen = {r["address"]: r for r in fresh.rows(bigger.STORE)}, json.load(open(bigger.CHOSEN))
    middle = lambda a: [statistics.median(bigger.clumps(seen[bigger.sized(a, t, n)]) for n in bigger.NEW) for t in (bigger.SMALL, bigger.LARGE)]
    grew = [a for worlds in chosen.values() for a in worlds if bigger.passes(*middle(a))]
    rest = sorted(set(chosen["others"]) - set(grew))
    json.dump({"grew twice": grew, "did not": random.Random(1008).sample(rest, OTHERS)}, open(CHOSEN, "w"), indent=0)
    print(len(grew), "grew twice,", OTHERS, "others from", len(rest))


def jobs():
    """Seed by seed, and in both sizes, so that every world can be read early."""
    if not os.path.exists(CHOSEN): return []
    return [(kind, bigger.sized(a, t, n), STEPS) for n in SEEDS for kind, worlds in json.load(open(CHOSEN)).items() for a in worlds for t in SIZES]


def read():
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    print(f"{len(seen)} of {len(jobs())} worlds are played, {sum(r['seconds'] for r in seen.values()) / 3600:.1f} hours")
    for kind, worlds in json.load(open(CHOSEN)).items():
        done = [a for a in worlds if all(bigger.sized(a, t, n) in seen for t in SIZES for n in SEEDS)]
        rows = {a: [[seen[bigger.sized(a, t, n)] for n in SEEDS] for t in SIZES] for a in done}
        clump = {a: [statistics.median(map(bigger.clumps, six)) for six in rows[a]] for a in done}
        say = lambda six, key: statistics.median([r["readings"].get(key) or 0 for r in six if fresh.alive(r)] or [0])
        live = [a for a in done if all(sum(map(fresh.alive, six)) >= 4 for six in rows[a])]
        on = sorted((a for a in done if bigger.passes(*clump[a])), key=lambda a: -clump[a][1])
        good = [a for a in on if say(rows[a][1], "top_hub") <= 0.05 and say(rows[a][1], "births") >= 0.001 and say(rows[a][1], "in_core") >= 0.8]
        print(f"\n{kind}: {len(done)} of {len(worlds)} are played; {len(live)} live in both sizes, in at least 4 of 6 worlds; {len(on)} go on growing; {len(good)} of these without a hub, awake and full of loops")
        if live:
            print(f"  kinds of lives, large over small, the middle of those that live: {statistics.median(say(rows[a][1], 'life_kinds') / max(say(rows[a][0], 'life_kinds'), 1e-9) for a in live):.2f}")
        for a in on:
            big = rows[a][1]
            print(f"  {clump[a][0]:6.2f} -> {clump[a][1]:6.2f}   agents {say(big, 'agents'):6.0f}   links {2 * say(big, 'links_per_agent'):5.1f}   in loops {say(big, 'in_core'):.2f}   largest hub {say(big, 'top_hub'):.3f}   kinds of lives {say(rows[a][0], 'life_kinds'):5.1f} -> {say(big, 'life_kinds'):5.1f}   births {say(big, 'births'):.4f}   {'GOOD ' if a in good else ''}{a}")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": fresh.run(jobs(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE)
    else: {"choose": choose, "read": read}[what]()
