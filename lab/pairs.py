"""U5: does it matter whether links that nobody uses are cut? Worlds drawn by chance, each played with and without it.

    python3.12 lab/pairs.py choose           draws the worlds and writes them to notebook/data/fresh-pairs-chosen.json. Done once
    python3.12 lab/pairs.py more             draws 100 more, as the plan asks if fewer than 80 live in both ways. Done once
    python3.12 lab/pairs.py play [workers]   plays them, one line for each world in notebook/data/fresh-pairs.jsonl
    python3.12 lab/pairs.py                  reads what there is
    python3.12 lab/pairs.py apart            reads the worlds where all unused links are cut apart from those where only safe ones are

The two worlds of a pair have the same start and the same seed, and differ in this one rule only.
"""
import collections, json, math, os, random, statistics, sys
import fresh, healthy, shared, variety

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-pairs{x}" for x in ("-chosen.json", ".jsonl"))
WORLDS, MORE, ENOUGH, STEPS, PATIENCE, SURE = 200, 100, 80, 1024, 1800, 3
WAYS = ("cut", "never")
# How links move, with and without the cutting of unused ones. Where that is set by itself, `prune_after` says it.
NEVER = {"cut": "stay", "step_on_and_cut": "step_on", "buy_and_cut": "buy", "buy_step_on_and_cut": "buy_and_step_on"}
CUT = {v: k for k, v in NEVER.items()}
room = lambda r: r["distance"] / r["twin.distance"] if r.get("distance") and r.get("twin.distance") else None
key = lambda k: lambda r: r.get(k)
# What is compared, and whether more of it is better for the health of a world (branch M).
READ = {"room over the twin": room, "share in loops": key("in_core"), "largest hub": key("top_hub"), "links for each agent": key("links_per_agent"), "inequality": key("gini"),
        "clumping over the twin": shared.over, "kinds of lives": key("life_kinds"), "births": key("births"), "agents": key("agents")}


def pair(world, luck):
    """The same world in both ways, or nothing if more than this one rule would have to change."""
    is_ = healthy.told(world)
    links = is_["links"][0]
    if links == "lapse":
        now = is_["prune_after"][0]
        when = now if now != "never" else luck.choice(["contest", "births", "both"])
        two = {"cut": healthy.name(f"{world};prune_after={when}"), "never": healthy.name(f"{world};prune_after=never")}
    else:
        two = {"cut": healthy.name(f"{world};links={CUT.get(links, links)}"), "never": healthy.name(f"{world};links={NEVER.get(links, links)}")}
    if None in two.values() or two["cut"] == two["never"]:
        return None
    a, b = (healthy.told(two[w]) for w in WAYS)
    differ = {k for k in a if a[k][0] != b[k][0] and (a[k][1] or b[k][1])}
    return two if differ == {"prune_after" if links == "lapse" else "links"} else None


def choose(chosen=(), more=WORLDS, seed=1006):
    luck, options, chosen, left = random.Random(seed), healthy.options(), list(chosen), 0
    most = len(chosen) + more
    while len(chosen) < most:
        two = pair(healthy.name(f"{fresh.draw(luck, options, False)};seed={8000 + len(chosen)}"), luck)
        if two: chosen.append(two)
        else: left += 1
    json.dump(chosen, open(CHOSEN, "w"), indent=0)
    print(len(chosen), "pairs;", left, "drawn worlds left out, because more than this rule would have changed;", len({p["cut"] for p in chosen}), "different")
    print("how links move in them:", dict(collections.Counter(healthy.told(p["cut"])["links"][0] for p in chosen)))


def jobs():
    return [(way, p[way], STEPS) for p in json.load(open(CHOSEN)) for way in WAYS]


def error(values):
    """The error of a mean. Never less than one other world among them would make."""
    return math.sqrt(max(statistics.variance(values), 1 / len(values)) / len(values))


def read():
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    every = json.load(open(CHOSEN))
    have = [[seen[p[w]] for w in WAYS] for p in every if all(p[w] in seen for w in WAYS)]
    print(f"{len(have)} of {len(every)} pairs are played, {sum(r['seconds'] for p in have for r in p) / 3600:.1f} hours")
    if len(have) < 20: return
    compare(have, WAYS)


def safe(world):
    """Whether only those unused links are cut whose ends share neighbours. With `largest_piece` and with `prune_needs=0` all go."""
    is_ = healthy.told(world)
    return is_["prune_needs"][0] != "0" if is_["links"][0] == "lapse" else is_["deaths"][0] != "largest_piece"


def apart():
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    have = [(safe(p["cut"]), [seen[p[w]] for w in WAYS]) for p in json.load(open(CHOSEN)) if all(p[w] in seen for w in WAYS)]
    for kind, title in ((False, "all unused links are cut"), (True, "only unused links whose ends share neighbours are cut")):
        mine = [two for k, two in have if k == kind]
        print(f"\n== {title}: {len(mine)} pairs")
        compare(mine, WAYS)


def compare(have, ways):
    """Pairs of worlds that differ in one rule: who lives, and what is different where both live. Returns what is shown."""
    for k, way in enumerate(ways):
        mine = [p[k] for p in have]
        living = [r for r in mine if fresh.alive(r)]
        lost = [variety.missed(r["readings"]) for r in living]
        print(f"  {way:<12} {len(living)} live, {sum(not m for m in lost)} healthy; ends {dict(collections.Counter(r['end'] for r in mine))}; lines missed by the living: " + ", ".join(f"{x} {n / len(living):.0%}" for x, n in collections.Counter(x for m in lost for x in m).most_common()))
    only = [sum(fresh.alive(p[k]) and not fresh.alive(p[1 - k]) for p in have) for k in (0, 1)]
    print(f"  lives only if {ways[0]}: {only[0]}, only if {ways[1]}: {only[1]}. In its own errors: {(only[1] - only[0]) / math.sqrt(max(1, sum(only))):+.1f}")
    both, shown = [p for p in have if all(map(fresh.alive, p))], []
    if abs(only[1] - only[0]) >= SURE * math.sqrt(max(1, sum(only))): shown.append(('lives', (only[1] - only[0]) / len(have)))
    print(f"\n{len(both)} pairs live in both ways. With “{ways[1]}” against “{ways[0]}”:\n  {'':<26}more  less      middle {ways[0][:8]:<8} middle {ways[1][:8]:<8} shift of places   in its errors")
    if len(both) < 20: print('  too few'); return shown
    for label, value in READ.items():
        two = [v for p in both if None not in (v := [value(r["readings"]) for r in p])]
        if len(two) < 20: print(f"  {label:<26}too few"); continue
        # Places from 0 to 1 among all worlds of all these pairs, so that a few extreme worlds do not decide.
        place = shared.places([x for v in two for x in v])
        shift = [b - a for a, b in zip(place[::2], place[1::2])]
        z = statistics.mean(shift) / error(shift)
        if abs(z) >= SURE: shown.append((label, statistics.mean(shift)))
        print(f"  {label:<26}{sum(b > a for a, b in two):4}  {sum(b < a for a, b in two):4}   {statistics.median(a for a, _ in two):13.3f}   {statistics.median(b for _, b in two):15.3f}   {statistics.mean(shift):+15.3f}   {z:+13.1f}{'   SHOWN' if abs(z) >= SURE else ''}")
    print(f"\n  lines of health, in pairs that live in both ways:   met only if {ways[0]}   met only if {ways[1]}")
    for line in ("no centre", "hard to cut", "has room", "mixed", "uneven"):
        met = [[line not in variety.missed(r["readings"]) for r in p] for p in both]
        print(f"  {line:<50}{sum(a and not b for a, b in met):16}{sum(b and not a for a, b in met):24}")

    return shown

if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": fresh.run(jobs(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE)
    else: {"choose": choose, "more": lambda: choose(json.load(open(CHOSEN))[:WORLDS], MORE, 1007), "read": read, "apart": apart}[what]()
