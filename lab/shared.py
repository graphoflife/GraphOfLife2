"""U3: the shared draw. What do worlds drawn by chance look like, and which settings decide it?

    python3.12 lab/shared.py choose           draws the worlds and writes them to notebook/data/fresh-shared-chosen.json. Done once
    python3.12 lab/shared.py play [workers]   plays them, one line for each world in notebook/data/fresh-shared.jsonl
    python3.12 lab/shared.py                  reads what there is

The first half of the worlds says which settings seem to matter. Only what the second half says too is counted.
"""
import bisect, collections, json, math, random, statistics, sys
import fresh, healthy, variety

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-shared{x}" for x in ("-chosen.json", ".jsonl"))
WORLDS, STEPS, PATIENCE, LEAST = 1000, 1024, 1800, 15
FIRST, SECOND = 3, 2  # how many times its own error a difference must have in the first half, and in the second


def choose():
    luck, options, chosen = random.Random(1004), healthy.options(), []
    while len(chosen) < WORLDS:
        world = healthy.name(f"{fresh.draw(luck, options, False)};seed={7000 + len(chosen)}")
        told = healthy.told(world)
        # Only settings that this world reads, and that were drawn.
        chosen.append({"address": world, "is": {s: v[0] for s, v in told.items() if v[1] and s in options}})
    json.dump(chosen, open(CHOSEN, "w"), indent=0)
    print(len(chosen), "worlds,", len({c["address"] for c in chosen}), "different")


def jobs():
    return [("shared", c["address"], STEPS) for c in json.load(open(CHOSEN))]


def over(r):
    """How many times more a world clumps than its random twin."""
    return r["clump_links"] / r["twin.clump_links"] if r.get("clump_links") and r.get("twin.clump_links") else None


def places(values):
    """From 0 for the smallest to 1 for the largest."""
    order = sorted(values)
    return [(bisect.bisect_left(order, v) + bisect.bisect_right(order, v)) / 2 / len(order) for v in values]


def differences(worlds):
    """For each setting and value: how much higher the worlds with it stand than those that read the setting too but have another value, and in how many of its own errors."""
    by = collections.defaultdict(lambda: collections.defaultdict(list))
    for settings, y in worlds:
        for s, v in settings.items():
            by[s][v].append(y)
    out = {}
    for s, values in by.items():
        for v, a in values.items():
            b = [y for w, l in values.items() if w != v for y in l]
            if min(len(a), len(b)) >= LEAST:
                # Never less error than one world among them would make, so that equal worlds do not look certain.
                error = math.sqrt(sum(max(statistics.variance(l), 1 / len(l) / 4) / len(l) for l in (a, b)))
                out[s, v] = (statistics.mean(a) - statistics.mean(b), (statistics.mean(a) - statistics.mean(b)) / error, len(a))
    return out


def confirmed(worlds, half):
    first, second = differences([w[1:] for w in worlds if w[0] < half]), differences([w[1:] for w in worlds if w[0] >= half])
    seem = [k for k, d in first.items() if abs(d[1]) >= FIRST]
    sure = [k for k in seem if k in second and second[k][1] * math.copysign(1, first[k][1]) >= SECOND]
    return first, second, seem, sorted(sure, key=lambda k: -abs(second[k][0]))


def read():
    chosen, seen = json.load(open(CHOSEN)), {r["address"]: r for r in fresh.rows(STORE)}
    have = [(i, c["is"], seen[c["address"]]) for i, c in enumerate(chosen) if c["address"] in seen]
    living = [w for w in have if fresh.alive(w[2])]
    print(f"{len(have)} of {len(chosen)} worlds are played, {sum(w[2]['seconds'] for w in have) / 3600:.1f} hours. How they ended: {dict(collections.Counter(w[2]['end'] for w in have))}")
    print(f"{len(living)} live, {len(living) / max(1, len(have)):.0%}")
    dust = [w[2] for w in have if fresh.dust(w[2])]
    if dust: print(f"{len(dust)} are dust: at least 50 agents are left, {statistics.median(r['readings']['all_agents'] for r in dust):.0f} in the middle, but no piece has 50. {sum(r['end'] == 'asked' for r in dust)} of them were played to the end")
    if len(living) < 50:
        return
    ratio = [x for w in living if (x := over(w[2]["readings"])) is not None]
    cuts = lambda l: ", ".join(f"{x:.2f}" for x in statistics.quantiles(l, n=10))
    print(f"clumping over the twin: {len(ratio)} read; from tenth to tenth {cuts(ratio)}; twice as much or more: {sum(x >= 2 for x in ratio)}, {sum(x >= 2 for x in ratio) / len(living):.0%} of the living")
    print(f"kinds of lives, from tenth to tenth: {cuts([w[2]['readings'].get('life_kinds') or 0 for w in living])}")
    misses = [variety.missed(w[2]["readings"]) for w in living]
    print(f"healthy: {sum(not m for m in misses)}; one line missed: {sum(len(m) == 1 for m in misses)}; lines missed: {dict(collections.Counter(x for m in misses for x in m))}")
    questions = {"lives": [(i, s, float(fresh.alive(r))) for i, s, r in have]}
    for label, value in (("clumps over its twin", over), ("kinds of lives", lambda r: r.get("life_kinds"))):
        some = [(i, s, v) for i, s, r in living if (v := value(r["readings"])) is not None]
        questions[label] = [(i, s, p) for (i, s, _), p in zip(some, places([v for *_, v in some]))]
    for label, worlds in questions.items():
        first, second, seem, sure = confirmed(worlds, WORLDS // 2)
        print(f"\n{label}: {len(first)} values could be tested, {len(seem)} seem to matter, {len(sure)} are confirmed, in {len({s for s, _ in sure})} settings: {', '.join(dict.fromkeys(s for s, _ in sure))}")
        print("  setting and value                          first half        second half       worlds with it")
        for k in sure:
            print(f"  {k[0] + '=' + k[1]:<40}  {first[k][0]:+.2f} ({first[k][1]:+5.1f})   {second[k][0]:+.2f} ({second[k][1]:+5.1f})   {first[k][2]:4} {second[k][2]:4}{'   PART' if k[0] in healthy.PARTS else ''}")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": fresh.run(jobs(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE)
    else: {"choose": choose, "read": read}[what]()
