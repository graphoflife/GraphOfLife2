"""Branch M: which worlds are healthy, and which hold the most kinds of lives side by side?

    python3.12 lab/variety.py choose      chooses the laws of M1 and writes them to notebook/data/variety.json. Done once
    python3.12 lab/design.py variety      asks for the worlds of M1
    python3.12 lab/variety.py             M1: reads them
"""
import collections, json, os, statistics, sys
import atlas, flow, forecast, growth

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHOSEN = f"{HERE}/notebook/data/variety.json"
TOKENS, STEPS, SEED = 16384, 4096, 71
DRAWN, NEAR = 200, 60
# The first Graph of Life, and the law of the atlas with healthy worlds whose rule for broken pieces is not local either.
OLD = ("321213222", "311203222")

# The lines of the first Graph of Life. They only say whether a world is healthy, not how diverse it is.
HEALTH = {
    "no centre": lambda r: r["top_hub"] <= 0.05 and 3 <= 2 * r["links_per_agent"] <= 12,
    "hard to cut": lambda r: r["in_core"] >= 0.8 and r["agent_cut"] <= 0.15 and r["link_cut"] <= 0.15,
    "has room": lambda r: r["distance"] >= 1.3 * (r.get("twin.distance") or 1e9) and 2 <= r["dimension"] <= 5,
    "mixed": lambda r: max(r["wealth_alike"], r["links_alike"], r["age_alike"]) < 0.8 and r["strategy_bits"] >= 1,
    "uneven": lambda r: r["gini"] >= 0.46,
}


def alive(r):
    return r.get("agents", 0) >= 100


def missed(r):
    """The lines a world does not meet. None: it is healthy."""
    return [name for name, line in HEALTH.items() if not line(r)] if alive(r) else ["alive"]


def early(r):
    """How many of the lines a stored world meets that was read before the new readings came."""
    return ((r["top_hub"] <= 0.05 and 3 <= 2 * r["links_per_agent"] <= 12) + (r["in_core"] >= 0.8) + HEALTH["has room"](r)
            + (r["strategy_bits"] >= 1) + (r["gini"] >= 0.46) + (r["births"] >= 0.001))


def choose():
    import design
    db, met, known = atlas.connect(), collections.defaultdict(list), set()
    for row in db.execute("select address, law, readings, tokens from runs where state='done'"):
        digits, *behind = row["address"].split("-")
        known.add(digits)
        if digits[6] == "2" or row["tokens"] != TOKENS or any(p[0] in "drjkw" for p in behind):
            continue
        r = json.loads(row["readings"])
        met[digits].append((early(r), r["gini"]) if alive(r) else (0, 0))
    # Closest to healthy: the lines met on average, then the inequality, which is missed most often.
    near = sorted(met, key=lambda law: tuple(-statistics.mean(x[k] for x in met[law]) for k in (0, 1)))[:NEAR]
    # Laws with fights that nobody has played, with rules that agents can follow.
    drawn = design.spread([law for law in design.laws() if law[0] in "123" and law[6] != "2" and law not in known], DRAWN, 5)
    with open(CHOSEN, "w") as f:
        json.dump({"near": near, "drawn": sorted(drawn)}, f, indent=0)


def groups():
    chosen = json.load(open(CHOSEN))
    return {"drawn by chance": chosen["drawn"], "closest in the atlas": chosen["near"], "growing": list(flow.GROW + growth.GROWING), "old": list(OLD)}


def wanted():
    for law in dict.fromkeys(law for laws in groups().values() for law in laws):
        for start in forecast.STARTS:
            yield TOKENS, forecast.address(law, TOKENS, SEED, start), STEPS


def read():
    seen = {}
    for r in atlas.finished(atlas.connect(), "M"):
        if r["seed"] == SEED and r["tokens"] == TOKENS and r["steps"] == STEPS:
            seen[r["address"]] = r["readings"]
    both = {}
    for law in dict.fromkeys(law for laws in groups().values() for law in laws):
        rows = [seen.get(forecast.address(law, TOKENS, SEED, start)) for start in forecast.STARTS]
        if None not in rows:
            both[law] = rows
    def kinds(law):
        """Of the two starts the one with fewer. A dead world has none."""
        return min(r.get("life_kinds", 0) if alive(r) else 0 for r in both[law])
    print(f"{len(both)} laws read, {len(both) * 2} worlds")
    for name, laws in groups().items():
        laws = [law for law in laws if law in both]
        living = [law for law in laws if all(map(alive, both[law]))]
        healthy = [law for law in laws if not any(map(missed, both[law]))]
        once = [law for law in laws if not all(map(missed, both[law]))]
        lost = collections.Counter(line for law in living for r in both[law] for line in missed(r))
        print(f"\n{name}: {len(laws)} laws, {len(living)} live from both starts; healthy from both starts: {len(healthy)} {' '.join(healthy)}; from one at least: {len(once)}")
        if living:
            print(f"   kinds of lives, the middle law: {statistics.median(map(kinds, living)):.1f}, the best: {max(map(kinds, living)):.1f}")
            print("   lines missed by the living: " + ", ".join(f"{line} {n / 2 / len(living):.0%}" for line, n in lost.most_common()))
    print("\nthe most kinds of lives\nlaw         lives  wealth  links   age   minds   gini   hub  room/twin  agent cut   missed (ring | 32 founders)")
    for law in sorted(both, key=kinds, reverse=True)[:24]:
        mid = lambda key: statistics.mean(r.get(key) or 0 for r in both[law])
        print(f"{law}  {kinds(law):6.1f}  {mid('wealth_kinds'):6.1f} {mid('links_kinds'):6.1f} {mid('age_kinds'):5.1f}  {2 ** mid('strategy_bits'):6.1f}  {mid('gini'):5.2f} {mid('top_hub'):5.3f}  "
              f"{statistics.mean(r['distance'] / (r.get('twin.distance') or 1e9) for r in both[law]):8.2f}  {mid('agent_cut'):9.2f}   {' | '.join(', '.join(missed(r)) or 'HEALTHY' for r in both[law])}")


if __name__ == "__main__":
    choose() if "choose" in sys.argv else read()
