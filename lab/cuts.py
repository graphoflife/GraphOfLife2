"""U9: is it better to cut every unused link, only the safe ones, or none? Worlds drawn by chance, each played in two or three ways.

    python3.12 lab/cuts.py choose           draws the worlds and writes them to notebook/data/fresh-cuts-chosen.json. Done once
    python3.12 lab/cuts.py play [workers]   plays them, one line for each world in notebook/data/fresh-cuts.jsonl
    python3.12 lab/cuts.py                  each two ways compared: over all worlds, where pieces that break off die, and where they live on
    python3.12 lab/cuts.py lost             how the worlds end that do not live

`strict` cuts every unused link, `mild` only those whose two ends share a neighbour, so that no cut breaks the network, `never` cuts none.
The worlds of one draw have the same start and the same seed, and differ in this one rule only. Where links cost nothing something must cut them, so there
`never` does not exist and only the other two are played.
"""
import collections, json, os, random, statistics, sys
from concurrent.futures import ThreadPoolExecutor
import fresh, healthy, pairs, variety

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-cuts{x}" for x in ("-chosen.json", ".jsonl"))
PARTS, WORLDS, STEPS, PATIENCE = 4, 100, 1024, 1800
WAYS = ("strict", "mild", "never")
RULE = {"prune_after", "prune_needs"}


def ways(world, luck):
    """The same world in all ways that there are for it, or nothing if a second rule would have to change between the first two."""
    now = healthy.told(world)["prune_after"][0]
    differ = lambda a, b: {k for k in a if a[k][0] != b[k][0] and (a[k][1] or b[k][1])}
    # A world that was drawn without cuts gets the first moment for them that goes with its other rules.
    for when in ([now] if now != "never" else luck.sample(["contest", "births", "both"], 3)):
        change = {"strict": f"prune_after={when},prune_needs=0", "mild": f"prune_after={when},prune_needs=1", "never": "prune_after=never,prune_needs=0"}
        out = {w: healthy.name(f"{world};{c}") for w, c in change.items()}
        if None in (out["strict"], out["mild"]): continue
        told = {w: healthy.told(a) for w, a in out.items() if a}
        if differ(told["strict"], told["mild"]) != {"prune_needs"}: continue
        if not out["never"] or not all("prune_after" in (d := differ(told[w], told["never"])) and d <= RULE for w in ("strict", "mild")): out["never"] = None
        return out
    return None


def drawn(part):
    luck, options, out, other, left = random.Random(1200 + part), healthy.options(), [], 0, 0
    while len(out) < WORLDS:
        world = fresh.draw(luck, options, False)
        # Only where the cutting of links has settings of its own can strict and mild cuts be told apart by one rule.
        if healthy.parts(world)["links"] != "lapse": other += 1; continue
        found = ways(healthy.name(f"{world};seed={30000 + 1000 * part + len(out)}"), luck)
        if found: out.append(found)
        else: left += 1
    return out, other, left


def choose():
    with ThreadPoolExecutor(3) as pool: parts = list(pool.map(drawn, range(PARTS)))
    chosen = [w for out, _, _ in parts for w in out]
    json.dump(chosen, open(CHOSEN, "w"), indent=0)
    print(f"{len(chosen)} worlds, {sum(w['never'] is not None for w in chosen)} of them also without cuts, {len({a for w in chosen for a in w.values() if a})} to play; drawn again: {sum(p[1] for p in parts)} because links move by another rule, {sum(p[2] for p in parts)} because a second rule would change")
    print("pieces that break off:", dict(collections.Counter("die" if dies(w["strict"]) else "live on" for w in chosen)))


def dies(world):
    """Whether only the largest piece lives on."""
    is_ = healthy.told(world)
    return is_["cull"][0] == "largest" if is_["deaths"][0] == "estate" else is_["deaths"][0] == "largest_piece"


def jobs():
    return [(way, w[way], STEPS) for w in json.load(open(CHOSEN)) for way in WAYS if w[way]] if os.path.exists(CHOSEN) else []


def read():
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    every = json.load(open(CHOSEN))
    have = [w for w in every if all(a in seen for a in w.values() if a)]
    print(f"{len(have)} of {len(every)} worlds are played in all their ways, {sum(r['seconds'] for r in seen.values()) / 3600:.1f} hours")
    if not have: return
    end = {id(w): dies(w["strict"]) for w in have}
    for title, some in (("all worlds", have), ("pieces that break off die", [w for w in have if end[id(w)]]), ("pieces that break off live on", [w for w in have if not end[id(w)]])):
        for a, b in (("strict", "mild"), ("strict", "never"), ("mild", "never")):
            two = [[seen[w[a]], seen[w[b]]] for w in some if w[a] and w[b]]
            print(f"\n== {title}: {b} against {a}, {len(two)} pairs")
            if all(any(fresh.alive(p[k]) for p in two) for k in (0, 1)): pairs.compare(two, (a, b))
            else: print("  in one of the two ways nothing lives")
    for a in WAYS:
        rows = [seen[w[a]] for w in have if w[a]]
        print(f"\n{a}: {len(rows)} worlds, {sum(r['end'] == 'too many links' for r in rows)} end with too many links, {sum(fresh.alive(r) and not variety.missed(r['readings']) for r in rows)} healthy")


def lost():
    """How the worlds end that do not live, and which worlds are healthy."""
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    every = [(w, dies(w["strict"])) for w in json.load(open(CHOSEN)) if all(a in seen for a in w.values() if a)]
    for kind, title in ((True, "pieces that break off die"), (False, "pieces that break off live on")):
        for way in WAYS:
            mine = [seen[w[way]] for w, d in every if d == kind and w[way]]
            gone = [r for r in mine if not fresh.alive(r)]
            fallen = [r["readings"] for r in gone if fresh.dust(r)]
            print(f"{title}, {way}: {len(mine)} worlds, {len(gone)} do not live; {len(fallen)} of these are dust, in the middle with {statistics.median([r['all_agents'] for r in fallen] or [0]):.0f} agents and a largest piece of {statistics.median([r['agents'] for r in fallen] or [0]):.0f}; without any link {sum(r['agents'] <= 1 for r in fallen)}")
    for w, _ in every:
        for way, a in w.items():
            if a and fresh.alive(seen[a]) and not variety.missed(seen[a]["readings"]):
                r = seen[a]["readings"]
                print(f"healthy, {way}: {a}, agents {r['agents']}, births {r['births']:.4f}, kinds of lives {r['life_kinds']:.1f}, links {2 * r['links_per_agent']:.1f}; the other ways: " + ", ".join(f"{o} {seen[b]['end']} {seen[b]['readings'].get('agents', 0)}" for o, b in w.items() if b and o != way))


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": fresh.run(jobs(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE)
    else: {"choose": choose, "read": read, "lost": lost}[what]()
