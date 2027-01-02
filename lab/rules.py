"""U18: 5,000 more worlds of the new engine, drawn by chance. Which rules matter, can we tell from them who lives, and is any world a space?

    python3.12 lab/rules.py ask      puts them in the queue of lab/worlds.py (branch U18)
    python3.12 lab/rules.py more     puts 5,000 further ones in the queue: the draw goes on where it stopped
    python3.12 lab/rules.py          reads the first 5,000, for the predictions
    python3.12 lab/rules.py all      and names every rule that was confirmed
    python3.12 lab/rules.py fresh    what stands out in all of the first 5,000 is asked again in the further 5,000

The worlds are read in two halves. In the first one every answer to every question is held against the other answers to it. What stands out there by
three of its own errors or more is asked again in the second half, where it must point the same way by two errors. So chance alone confirms hardly anything.
"""
import collections, json, math, random, statistics, sys
import worlds

WORLDS, STEPS, LUCK, LEAST, FEWEST = 5000, 1024, 2029, 50, 30
# With the further ones, which the author asked for while the first were being played.
MORE, KEEP = 10000, "layers=8|16|32"
# What is asked about a world. The first question is asked of all worlds, the others of those that are awake.
ASKED = {
    "lives": None,
    "agents": lambda r: r["agents"],
    "births": lambda r: r["births"],
    "kinds of lives": lambda r: r.get("life_kinds") or 0,
    "unequal tokens": lambda r: r["gini"],
    "largest hub": lambda r: r["top_hub"],
    "links for each agent": lambda r: r["links_per_agent"],
    "agents in loops": lambda r: r["in_core"],
    "clumping over the twin": lambda r: r["clump_far"] / r["twin.clump_far"] if r.get("clump_far") and r.get("twin.clump_far") else 0,
}
# Which old branch asked about a setting. What is not named here belongs to none of them.
BRANCH = {"C, links by choice": "consent finds seekers way fare instead offered given seek_rate by_chance_too with_parent", "D, games": "game", "F, minds": "minds layers digits passes message memory chance_inputs noise",
          "P, rules of older projects": "oldest buys_life union side winner living change second_parent", "R, springs and veins": "springs veins income_to new_tokens", "S, the start and the order": "founders ring moved rival",
          "U, links that end": "ends unused_for needs_shared minds_cut"}


def rows(db):
    """Each drawn world with its answers, as far as it is played to its end. A question that means nothing in a world is not answered there."""
    out = []
    for nth, r in enumerate(db.execute("select * from runs where branch='U18' and steps=? order by id", (STEPS,))):
        if r["state"] != "done": continue  # where the time ran out, we do not know
        seen = json.loads(r["readings"] or "{}")
        out.append({"world": r["world"], "further": nth >= WORLDS, "lives": r["ending"] == "asked" and (seen.get("agents") or 0) >= LEAST, "seen": seen, "shape": json.loads(r["shape"] or "{}")})
    told = worlds.life("names", text="\n".join(r["world"] for r in out) + "\n") if out else []
    assert told == [r["world"] for r in out]
    for r in out: r["answers"] = answers(r["world"])
    return out




def answers(world):
    """The settings of a world by name, read from `life settings`."""
    return {k: s["word"] for k, s in json.loads("".join(worlds.life("settings", world))).items() if not s["idle"] and k not in ("order", "tokens", "seed")}


def awake(r):
    return r["lives"] and r["seen"]["births"] > 0 and r["seen"]["deaths"] > 0


def places(values):
    """From 0 for the smallest to 1 for the largest, so that no single world decides."""
    order = sorted(range(len(values)), key=values.__getitem__)
    out, k = [0.0] * len(values), 0
    while k < len(order):
        end = k
        while end < len(order) and values[order[end]] == values[order[k]]: end += 1
        for x in order[k:end]: out[x] = (k + end - 1) / 2 / max(1, len(order) - 1)
        k = end
    return out


def stands_out(some):
    """For each answer: how much higher the worlds with it stand than those with another answer to the same question, and in how many errors.
    `some`: (answers, value)."""
    by = collections.defaultdict(lambda: collections.defaultdict(list))
    for told, v in some:
        for name, word in told.items(): by[name][word].append(v)
    out = {}
    for name, groups in by.items():
        for word, a in groups.items():
            b = [v for w, g in groups.items() if w != word for v in g]
            if len(a) < FEWEST or len(b) < FEWEST: continue
            error = math.sqrt(statistics.variance(a) / len(a) + statistics.variance(b) / len(b))
            if error > 0: out[name, word] = (statistics.mean(a) - statistics.mean(b), (statistics.mean(a) - statistics.mean(b)) / error)
    return out


def found(all_, half):
    """For each question about worlds: what stood out in the first half, and what of it was confirmed in the second."""
    out = {}
    for name, of in ASKED.items():
        parts = []
        for part in (all_[:half], all_[half:]):
            if of: part = [r for r in part if awake(r)]
            values = places([of(r["seen"]) for r in part]) if of else [float(r["lives"]) for r in part]
            parts.append(stands_out(list(zip([r["answers"] for r in part], values))))
        first = {k: v for k, v in parts[0].items() if abs(v[1]) >= 3}
        out[name] = len(parts[0]), first, {k: (v, parts[1][k]) for k, v in first.items() if k in parts[1] and v[1] * parts[1][k][1] > 0 and abs(parts[1][k][1]) >= 2}
    return out


def forecast(all_, half):
    """Learns from the first half how often worlds with each answer live, adds this up for each world of the second half, and says how often a living
    world stands above a dead one. 0.5 is chance, 1 is always right."""
    lives = [r["lives"] for r in all_[:half]]
    base = (sum(lives) + 1) / (len(lives) + 2)
    yes, no = collections.Counter(), collections.Counter()
    for r in all_[:half]:
        for x in facts(r): (yes if r["lives"] else no)[x] += 1
    weight = {x: math.log((yes[x] + 5 * base) / (yes[x] + no[x] + 5) / base) - math.log((no[x] + 5 * (1 - base)) / (yes[x] + no[x] + 5) / (1 - base)) for x in yes.keys() | no.keys()}
    score = [sum(weight.get(x, 0) for x in facts(r)) for r in all_[half:]]
    at = places(score)
    live = [a for a, r in zip(at, all_[half:]) if r["lives"]]
    n, m = len(live), len(at) - len(live)
    return ((sum(live) * (len(at) - 1)) - n * (n - 1) / 2) / (n * m) if n and m else float("nan")


def facts(r):
    return [*r["answers"].items(), *(("phase", p) for p in "ifgcbnudm" if p not in r["world"].split("-")[0])]


def near_space(r):
    """A first look only: both numbers near three, in one piece, and far larger than a tangle would be."""
    s = r["shape"]
    return r["lives"] and s.get("largest", 0) >= 0.9 and all(2.5 <= (s.get(k) or 0) <= 3.5 for k in ("dimension", "dimension_walk")) and s["nodes"] >= 200


def read(everything, fresh=False):
    all_ = [r for r in rows(worlds.connect()) if fresh or not r["further"]]
    half = sum(not r["further"] for r in all_) if fresh else WORLDS // 2
    print(f"{len(all_)} of {MORE if fresh else WORLDS} worlds are played, {sum(r['lives'] for r in all_)} live ({statistics.mean(r['lives'] for r in all_):.1%}), {sum(awake(r) for r in all_)} are awake")
    if len(all_) <= half + 100: return
    said = found(all_, half)
    for name, (tested, first, sure) in said.items():
        print(f"\n{name}: {tested} answers could be tested, {len(first)} stand out, {len(sure)} are confirmed, in {len({k[0] for k in sure})} settings")
        for (setting, word), (a, b) in sorted(sure.items(), key=lambda x: -abs(x[1][1][1]))[:None if everything else 8]: print(f"   {setting}={word}: {a[0]:+.2f} ({a[1]:+.1f} errors), then {b[0]:+.2f} ({b[1]:+.1f})")
    print("\nWhat the old branches asked, and which of their settings are confirmed for what")
    for branch, settings in BRANCH.items():
        has = {name: sorted({k[0] for k in sure if k[0] in settings.split()}) for name, (_, _, sure) in said.items()}
        print(f"   {branch}: " + ("; ".join(f"{n}: {', '.join(s)}" for n, s in has.items() if s) or "nothing"))
    print(f"\nFrom the rules alone a living world is told from a dead one in {forecast(all_, half):.0%} of the pairs")
    some = [r for r in all_ if near_space(r)]
    print(f"\n{len(some)} worlds have near three dimensions at the first look:")
    for r in some: print("  ", r["world"])


if __name__ == "__main__":
    if sys.argv[1:2] == ["ask"]: worlds.ask(worlds.connect(), worlds.drawn(WORLDS, LUCK, KEEP), STEPS, "U18", "drawn by chance from all settings", 50)
    elif sys.argv[1:2] == ["more"]: worlds.ask(worlds.connect(), worlds.drawn(MORE, LUCK, KEEP), STEPS, "U18", "drawn by chance from all settings", 50)
    else: read("all" in sys.argv, "fresh" in sys.argv)
