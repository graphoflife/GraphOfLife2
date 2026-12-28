"""Branch M: which worlds are healthy, and which hold the most kinds of lives side by side?

    python3.12 lab/variety.py choose      chooses the laws of M1 and writes them to notebook/data/variety.json. Done once
    python3.12 lab/design.py variety      asks for the worlds of M1
    python3.12 lab/variety.py             M1: reads them
    python3.12 lab/design.py variety-near  asks for the worlds of M2, one digit away from the three laws that miss a single line
    python3.12 lab/variety.py near        M2: reads them
    python3.12 lab/design.py variety-lasts asks for the worlds of M3: the twelve best, larger and longer
    python3.12 lab/variety.py lasts       M3: does the variety last, and does it grow with the world?
    python3.12 lab/design.py variety-fair  asks for the worlds of M4: the four laws of M2 that came closest, with new seeds at two sizes
    python3.12 lab/variety.py fair        M4: is one of them healthy as a law, and not by luck?
    python3.12 lab/design.py variety-stands asks for the worlds of M5: the two flow laws from other starts, longer and larger
    python3.12 lab/variety.py stands      M5: do they stay healthy?
"""
import collections, json, os, statistics, sys
import atlas, flow, forecast, growth
from number import bare, beside, digit, law as law_of, nine

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHOSEN = f"{HERE}/notebook/data/variety.json"
TOKENS, STEPS, SEED = 16384, 4096, 71
DRAWN, NEAR = 200, 60
# The first Graph of Life, and the law of the atlas with healthy worlds whose rule for broken pieces is not local either.
OLD = ("C3D2F1P2-B1H3-X2-L2K2", "C3D1F1P2-B0H3-X2-L2K2")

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
        digits = bare(row["address"])
        known.add(digits)
        if digit(digits, "X") == "2" or row["tokens"] != TOKENS or beside(row["address"], "Xt", "Mr", "Xj", "Xk", "Cw"):
            continue
        r = json.loads(row["readings"])
        met[digits].append((early(r), r["gini"]) if alive(r) else (0, 0))
    # Closest to healthy: the lines met on average, then the inequality, which is missed most often.
    near = sorted(met, key=lambda law: tuple(-statistics.mean(x[k] for x in met[law]) for k in (0, 1)))[:NEAR]
    # Laws with fights that nobody has played, with rules that agents can follow.
    drawn = design.spread([law for law in design.laws() if digit(law, "C") in "123" and digit(law, "X") != "2" and law not in known], DRAWN, 5)
    with open(CHOSEN, "w") as f:
        json.dump({"near": near, "drawn": sorted(drawn)}, f, indent=0)


def groups():
    chosen = json.load(open(CHOSEN))
    return {"drawn by chance": chosen["drawn"], "closest in the atlas": chosen["near"], "growing": list(flow.GROW + growth.GROWING), "old": list(OLD)}


def wanted():
    for law in dict.fromkeys(law for laws in groups().values() for law in laws):
        for start in forecast.STARTS:
            yield TOKENS, forecast.address(law, TOKENS, SEED, start), STEPS


def stored(tokens=TOKENS, steps=STEPS):
    return {r["address"]: r["readings"] for r in atlas.finished(atlas.connect(), "M") if r["tokens"] == tokens and r["steps"] == steps}


def read():
    seen, both = stored(), {}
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


# M2: the three laws of M1 that miss one line only, the same one from both starts.
ALMOST = ("C4F3P0-B0H4-X3-L0K0", "C4F3P2-B0H4-X3-L0K0", "C3D2F3P2-B2H2-X3-L3K2")
RATES = ("-Cw4", "-Cw6", "-Cw7")


def near():
    """Each of them, every local law that differs in one digit, and for the flow laws three other rates at which tokens wear off."""
    import design
    for base in ALMOST:
        for law in design.changed(base, range(9)):
            if digit(law, "X") != "2":
                yield base, law, ""
        if digit(base, "C") == "4":
            yield from ((base, base, rate) for rate in RATES)


def near_wanted():
    for law, rate in dict.fromkeys((law, rate) for _, law, rate in near()):
        for start in forecast.STARTS:
            yield TOKENS, forecast.address(law, TOKENS, SEED, start + rate), STEPS


def read_near():
    seen, healthy, once = stored(), set(), set()
    for base in ALMOST:
        print(f"\none digit away from {base}\nlaw          lives         gini        hub          room/twin    missed (ring | 32 founders)")
        for _, law, rate in (x for x in near() if x[0] == base):
            rows = [seen.get(forecast.address(law, TOKENS, SEED, start + rate)) for start in forecast.STARTS]
            if None in rows:
                continue
            miss = [missed(r) for r in rows]
            if not all(miss): once.add(law_of(law + rate))
            if not any(miss): healthy.add(law_of(law + rate))
            if all(map(alive, rows)):
                of = lambda f: " ".join(f"{f(r):5.2f}" for r in rows)
                print(f"{law_of(law + rate):<12} {' '.join(f'{r['life_kinds']:5.1f}' for r in rows)}   {of(lambda r: r['gini'])}   {of(lambda r: r['top_hub'])}   {of(lambda r: r['distance'] / (r.get('twin.distance') or 1e9))}   {' | '.join(', '.join(m) or 'HEALTHY' for m in miss)}")
            else:
                print(f"{law_of(law + rate):<12} died out, or nearly")
    print(f"\n{len(set(near_wanted()))} worlds; healthy from both starts: {len(healthy)} {' '.join(sorted(healthy))}\nfrom one start at least: {len(once)} {' '.join(sorted(once))}")


# M3: the best laws of M1 by the kinds of lives in their poorer start, without laws that differ from a better one in two digits or fewer.
BEST = ("C3D1F0P0-B0H3-X1-L3K2", "C4F2P0-B1H4-X3-L2K0", "C4F3P0-B0H2-X3-L4K0", "C4F3P0-B0H3-X1-L7K0", "C3D0F0P3-B0H3-X0-L3K2", "C4F3P0-B1H3-X3-L0K0",
        "C4F3P0-B0H4-X0-L5K0", "C4F3P2-B0H4-X3-L0K0", "C3D1F1P2-B0H3-X2-L2K2", "C2D1F1P0-B0H1-X3-L1K0", "C1F1P2-B0H1-X3-L6K0", "C3D2F0P0-B0H3-X3-L7K2")
SEEDS, STAGES = range(72, 78), ((16384, 4096), (16384, 16384), (65536, 4096))
KEPT, RISEN = 0.9, 1.25


def best(number=12):
    seen = stored()
    laws = dict.fromkeys(law for laws in groups().values() for law in laws)
    poorer = lambda law: min(r["life_kinds"] if alive(r) else 0 for r in (seen[forecast.address(law, TOKENS, SEED, start)] for start in forecast.STARTS))
    out = []
    for law in sorted(laws, key=poorer, reverse=True):
        if all(sum(a != b for a, b in zip(nine(law), nine(other))) > 2 for other in out):
            out.append(law)
    return out[:number]


def lasts_wanted():
    for tokens, steps in STAGES:
        for law in BEST:
            for start in forecast.STARTS:
                for seed in SEEDS:
                    yield tokens, forecast.address(law, tokens, seed, start), steps


def read_lasts():
    seen = {stage: stored(*stage) for stage in STAGES}
    kept, risen, whole = [], [], []
    print("the kinds of lives, the middle of six worlds, from the ring and from 32 founders\nlaw          16,384 tokens   4 times longer   4 times larger   lines met by all six, at 16,384 tokens")
    for law in BEST:
        cells = {}
        for stage in STAGES:
            for start in forecast.STARTS:
                cells[stage, start] = [seen[stage].get(forecast.address(law, stage[0], seed, start), {}) for seed in SEEDS]
        mid = {k: statistics.median(r.get("life_kinds", 0) if alive(r) else 0 for r in v) for k, v in cells.items()}
        first, longer, larger = ([mid[stage, start] for start in forecast.STARTS] for stage in STAGES)
        kept += [law] * all(b >= KEPT * a > 0 for a, b in zip(first, longer))
        risen += [law] * all(b >= RISEN * a > 0 for a, b in zip(first, larger))
        worlds = [r for start in forecast.STARTS for r in cells[STAGES[0], start]]
        whole += [r for r in worlds if not missed(r)]
        lost = collections.Counter(x for r in worlds for x in missed(r))
        print(f"{law}   " + "   ".join(f"{a:6.1f} {b:6.1f}" for a, b in (first, longer, larger)) + "   missed: " + ", ".join(f"{k} {v} of 12" for k, v in lost.most_common()))
    print(f"\nkeep it when played four times longer: {len(kept)} of {len(BEST)}: {' '.join(kept)}\nhold at least a quarter more kinds in the larger world: {len(risen)} of {len(BEST)}: {' '.join(risen)}\nhealthy worlds among them at 16,384 tokens: {len(whole)} of {12 * len(BEST)}")


# M4: the two laws of M2 with a healthy world, and the two that miss only "no centre", by little, from 32 founders.
CLOSE = (("C3D2F3P1-B2H2-X3-L3K2", ""), ("C3D2F3P2-B2H3-X3-L3K2", ""), ("C4F3P0-B0H4-X3-L0K0", "-Cw7"), ("C4F3P2-B0H4-X3-L0K0", "-Cw7"))
FAIR, ENOUGH = (16384, 65536), 8


def fair_wanted():
    for tokens in FAIR:
        for law, rate in CLOSE:
            for start in forecast.STARTS:
                for seed in SEEDS:
                    yield tokens, forecast.address(law, tokens, seed, start + rate), STEPS


def read_fair():
    found = []
    for tokens in FAIR:
        seen = stored(tokens)
        print(f"\n{tokens:,} tokens, twelve worlds each, half from the ring and half from 32 founders\nlaw           healthy   kinds of lives   gini   hub    richest   room/twin   missed")
        for law, rate in CLOSE:
            rows = [[seen.get(forecast.address(law, tokens, seed, start + rate), {}) for seed in SEEDS] for start in forecast.STARTS]
            living = [r for x in rows for r in x if alive(r)]
            whole = [sum(not missed(r) for r in x) for x in rows]
            found += [f"{law_of(law + rate)} at {tokens:,}"] * (sum(whole) >= ENOUGH)
            lost = collections.Counter(line for x in rows for r in x for line in missed(r))
            mid = lambda f: statistics.median(map(f, living)) if living else 0
            print(f"{law_of(law + rate):<12}   {whole[0]} + {whole[1]}   {mid(lambda r: r['life_kinds']):8.1f}         {mid(lambda r: r['gini']):.2f}   {mid(lambda r: r['top_hub']):.3f}   {mid(lambda r: r['richest']):.3f}   {mid(lambda r: r['distance'] / (r.get('twin.distance') or 1e9)):6.2f}     " + ", ".join(f"{k} {v}" for k, v in lost.most_common()))
    print(f"\nhealthy as a law, at least {ENOUGH} of 12 worlds: {len(found)} {', '.join(found)}")


# M5: the two flow laws with new seeds. Each case: how it begins, tokens, steps.
FLOWS, NEW = ("C4F3P0-B0H4-X3-L0K0", "C4F3P2-B0H4-X3-L0K0"), range(78, 84)
CASES = (("4 founders", "-Rf4", 65536, 4096), ("256 founders", "-Rf256", 65536, 4096), ("32 founders", "-Rf32", 65536, 4096),
         ("32, four times longer", "-Rf32", 65536, 16384), ("32, four times larger", "-Rf32", 262144, 4096), ("the ring, longer", "", 65536, 16384))


def stands_wanted():
    for law in FLOWS:
        for _, start, tokens, steps in CASES:
            for seed in NEW:
                yield tokens, forecast.address(law, tokens, seed, start + "-Cw7"), steps


def read_stands():
    for law in FLOWS:
        print(f"\n{law_of(law + "-Cw7")}, six worlds each\nbeginning                healthy   agents  kinds of lives   gini   hub    richest   room/twin  dimension   missed")
        for name, start, tokens, steps in CASES:
            seen = stored(tokens, steps)
            rows = [seen.get(forecast.address(law, tokens, seed, start + "-Cw7"), {}) for seed in NEW]
            living = [r for r in rows if alive(r)]
            if not living:
                print(f"{name:<24} not played, or dead")
                continue
            mid = lambda f: statistics.median(map(f, living))
            lost = collections.Counter(line for r in rows for line in missed(r))
            print(f"{name:<24}  {sum(not missed(r) for r in rows)} of 6  {mid(lambda r: r['agents']):7,.0f}  {mid(lambda r: r['life_kinds']):8.1f}         {mid(lambda r: r['gini']):.2f}   {mid(lambda r: r['top_hub']):.3f}   {mid(lambda r: r['richest']):.4f}   {mid(lambda r: r['distance'] / (r.get('twin.distance') or 1e9)):6.2f}   {mid(lambda r: r['dimension']):6.2f}       " + ", ".join(f"{k} {v}" for k, v in lost.most_common()))


if __name__ == "__main__":
    {"choose": choose, "near": read_near, "lasts": read_lasts, "fair": read_fair, "stands": read_stands, "best": lambda: print(best())}.get(sys.argv[-1], read)()
