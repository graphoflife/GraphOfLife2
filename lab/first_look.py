"""Reads U17, the first worlds of the new engine: which live, which question decides it, which settle, whether longer laws are richer, and whether
the order of turns matters. U16 asked the same of worlds whose phases had rhythms. They stand in atlas/worlds-U16.db, and only the engine of that day plays them.

    python3.12 lab/first_look.py [DATABASE]

Only the 1,000 worlds drawn by chance count. The examples and the marked worlds are shown at the end, apart.
"""
import collections, json, math, os, random, statistics, sys

import worlds

LARGE = {"tax": "What does living cost?", "flow": "Where do tokens run?", "gifts": "Whom do agents give tokens?", "contest": "What is contested?", "births": "When is a child born?",
         "finds": "How does it find somebody?", "ends": "When does a link end?", "gap": "What closes the gap of a dead one?", "minds": "What kind of mind?"}


def bits(share):
    return -sum(p * math.log2(p) for p in (share, 1 - share) if p > 0)


def told(groups):
    """How many bits a question tells about whether a world lives. `groups`: for each answer the list of yes (1) and no (0)."""
    all_ = [x for g in groups for x in g]
    return bits(statistics.mean(all_)) - sum(len(g) * bits(statistics.mean(g)) for g in groups) / len(all_)


def ranks(values):
    order, out, k = sorted(range(len(values)), key=values.__getitem__), [0.0] * len(values), 0
    while k < len(order):
        end = k
        while end < len(order) and values[order[end]] == values[order[k]]: end += 1
        for x in order[k:end]: out[x] = (k + end - 1) / 2
        k = end
    return out


def together(a, b):
    """The rank correlation, and how far chance alone gets in 19 of 20 cases."""
    return statistics.correlation(ranks(a), ranks(b)), 1.96 / math.sqrt(len(a) - 1)


def lives(r):
    return r["step"] >= r["steps"] and (r["seen"].get("agents") or 0) >= 50


def by_answer(rows, name, yes):
    groups = collections.defaultdict(list)
    for r in rows: groups[r["answers"][name]].append(int(yes(r)))
    return dict(sorted(groups.items(), key=lambda g: -statistics.mean(g[1])))


def questions(rows, names):
    luck, found = random.Random(16), []
    for name in names:
        groups = by_answer(rows, name, lives)
        flat, sizes, chance = [x for g in groups.values() for x in g], [len(g) for g in groups.values()], []
        for _ in range(500):
            luck.shuffle(flat)
            at, parts = 0, []
            for n in sizes: parts.append(flat[at:at + n]); at += n
            chance.append(told(parts))
        found.append((told(list(groups.values())), sorted(chance)[494], LARGE[name], groups))
    for tells, chance, ask, groups in sorted(found, key=lambda f: -f[0]):
        print(f"  {1000 * tells:5.0f} ({1000 * chance:2.0f})  {ask}  " + ", ".join(f"{a} {sum(g)}/{len(g)}" for a, g in groups.items()))


def turns(drawn):
    """Whether as many live where a mechanic is played all at once as where one after another acts. Only worlds in which this makes a difference."""
    print("\nU17e. Of the worlds in which a mechanic is played all at once, or one after another, so many live (and how often chance alone parts them as far):")
    told = [(json.loads("".join(worlds.life("settings", r["world"]))), int(lives(r))) for r in drawn]
    luck = random.Random(17)
    for name in [n for n in told[0][0] if n.endswith("_turns")]:
        here = [(t[name]["word"] == "together", x) for t, x in told if not t[name]["idle"]]
        both = [[x for at_once, x in here if at_once == side] for side in (True, False)]
        if not all(both): continue
        apart, flat, far = abs(statistics.mean(both[0]) - statistics.mean(both[1])), [x for _, x in here], 0
        for _ in range(20000):
            n = sum(luck.sample(flat, len(both[0])))
            far += abs(n / len(both[0]) - (sum(flat) - n) / len(both[1])) >= apart - 1e-9
        print(f"  {name:15} {sum(both[0])}/{len(both[0])} ({statistics.mean(both[0]):.0%})   {sum(both[1])}/{len(both[1])} ({statistics.mean(both[1]):.0%})   {far / 20000:.4f}")


def main():
    if sys.argv[1:]: worlds.PATH = os.path.abspath(sys.argv[1])
    db = worlds.connect()
    rows = [dict(r) | {"seen": json.loads(r["readings"] or "{}")} for r in db.execute("select * from runs where branch='U' and steps=1024 and state='done'")]
    words = {s["name"]: {a["code"]: a["word"] for a in s["answers"]} | {"-": "(never)"} for s in json.loads("".join(worlds.life("all-settings")))}
    for r in rows: r["answers"] = {name: words[name][code] for name, code in zip(LARGE, r["large"].split())}
    drawn = [r for r in rows if r["why"].startswith("drawn")]
    alive = [r for r in drawn if lives(r)]
    print(f"{len(drawn)} drawn worlds. Ends: {dict(collections.Counter(r['ending'] for r in drawn))}")
    print(f"U17a. {len(alive)} live.")

    print("\nU17b. How much each large question tells about whether a world lives, in thousandths of a bit (and what chance gives in 1 of 100 cases):")
    questions(drawn, LARGE)
    print("  Seen afterwards: the same, without the worlds in which nobody ever dies, or nobody is ever born")
    for name in ("gap", "births"): questions([r for r in drawn if r["answers"][name] != "(never)"], [name])

    settled = [r for r in alive if r["settled"] is not None]
    print(f"\nU17c. {len(settled)} of {len(alive)} living ones have settled ({len(settled) / len(alive):.0%}), at the ages {dict(sorted(collections.Counter(r['settled'] for r in settled).items()))}")

    some = [r for r in alive if r["seen"].get("life_kinds") is not None]
    print(f"\nU17d. Among {len(some)} living ones, lines of code and kinds of lives: rank correlation %.2f (chance: up to %.2f)" % together([r["lines"] for r in some], [r["seen"]["life_kinds"] for r in some]))
    # Not foreseen: a world without births or deaths has short laws and few kinds of lives anyway. Does it hold among those that have both?
    both = [r for r in some if "b" in (steps := r["world"].split("-")[0]) and "d" in steps]
    print(f"  among the {len(both)} with births and deaths: %.2f (chance: up to %.2f)" % together([r["lines"] for r in both], [r["seen"]["life_kinds"] for r in both]))
    simple = [r for r in both if r["answers"]["minds"] in ("fixed", "compares", "remembers", "listens", "rules")]
    print(f"  among the {len(simple)} of these with small minds: %.2f (chance: up to %.2f)" % together([r["lines"] for r in simple], [r["seen"]["life_kinds"] for r in simple]))
    phases = [len(r["world"].split("-")[0]) - 1 for r in both]
    print("  number of phases in place of lines, same worlds: %.2f" % together(phases, [r["seen"]["life_kinds"] for r in both])[0])
    print("  lines of code: %d to %d, middle %d" % (min(r["lines"] for r in some), max(r["lines"] for r in some), statistics.median(r["lines"] for r in some)))
    print("  the most kinds of lives:")
    for r in sorted(some, key=lambda r: -r["seen"]["life_kinds"])[:8]: print(f"    {r['seen']['life_kinds']:6.1f}  {r['lines']} lines  {r['seen']['agents']} agents  {r['world']}")

    if not sys.argv[1:]: turns(drawn)

    print("\nNot drawn, so not counted:")
    for r in rows:
        if r not in drawn: print(f"  {'lives' if lives(r) else r['ending']:15} {r['seen'].get('agents', 0):6} agents  {r['world']}")


if __name__ == "__main__":
    sys.exit(main())
