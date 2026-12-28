"""Branch H, experiment H1: two trades that feed each other. Do they last, do they mix, and do they build another network?

    python3.12 lab/design.py trades   asks for the worlds
    python3.12 lab/trades.py          reads them

Cy6: what wears off one trade is food for the other only; one child in 64 changes its trade. With Xt11 the trades are names only.
"""
import statistics
import atlas, forecast
from minds import differ
from number import law as law_of, name as numbered

LAWS = (("C4F3P2-B0H4-X3-L0K0", "-Cw7"), ("C4F3P0-B0H2-X3-L4K0", ""), ("C4F3P0-B0H2-X3-L6K0", ""), ("C4F3P2-B0H2-X3-L4K0", ""))
SEEDS, SIZES, STEPS = range(84, 90), (16384, 65536), 4096
KINDS = {"names": "-Xt11", "trades": ""}


def address(law, rate, kind, tokens, seed, start):
    return numbered(f"{law}-M3-T{tokens}-S{seed}{KINDS[kind]}{start}{rate}-Cy6")


def wanted():
    for tokens in SIZES:
        for law, rate in LAWS:
            for kind in KINDS:
                for start in forecast.STARTS:
                    for seed in SEEDS:
                        yield tokens, address(law, rate, kind, tokens, seed, start), STEPS


READ = {
    "agents": lambda r: r.get("agents", 0), "links/agent": lambda r: r.get("links_per_agent", 0), "clumping": lambda r: (r.get("clump_far") or 0) / (r.get("twin.clump_far") or 1e9),
    "clustering": lambda r: r.get("clustering", 0), "kinds of lives": lambda r: r.get("life_kinds", 0), "births": lambda r: r.get("births", 0), "Gini": lambda r: r.get("gini", 0),
    "food": lambda r: r.get("on_ground", 0), "largest hub": lambda r: r.get("top_hub", 0), "distance": lambda r: r.get("distance", 0), "dimension": lambda r: r.get("dimension", 0),
    "rarer": lambda r: r.get("trade_rarer", 0), "mixed": lambda r: r.get("trade_mixed", 0),
}


def read(db):
    seen = {r["address"]: {} if r["ending"] == "dead" else r["readings"] for r in atlas.finished(db, "H") if r["steps"] == STEPS}
    lost, counts = 0, {name: [] for name in READ}
    for law, rate in LAWS:
        for tokens in SIZES:
            for start in forecast.STARTS:
                rows = {k: [seen.get(address(law, rate, k, tokens, s, start)) for s in SEEDS] for k in KINDS}
                if any(r is None for v in rows.values() for r in v):
                    print(f"{law_of(law + rate)} {tokens:,} {start or 'ring'}: not finished")
                    continue
                lost += sum(not r or r["trade_rarer"] == 0 for r in rows["trades"])
                print(f"\n{law_of(law + rate)}, {tokens:,} tokens, from {'32 founders' if start else 'the ring'}: names only, two trades")
                for name, of in READ.items():
                    a, b = ([of(r) for r in rows[k]] for k in ("names", "trades"))
                    mark = differ(a, b)
                    print(f"  {name:<15} {statistics.median(a):9.3f} {statistics.median(b):9.3f}  {'  differ' if mark else ''}")
                    if mark:
                        counts[name].append((law, tokens, start, statistics.median(b) > statistics.median(a)))
    print(f"\nworlds with two trades that died or lost one: {lost} of {len(LAWS) * len(SIZES) * len(forecast.STARTS) * len(SEEDS)}")
    for name, found in counts.items():
        up, down = ([law for law, _ in LAWS if sum(x[0] == law and x[1] == SIZES[-1] and x[3] == way for x in found) == len(forecast.STARTS)] for way in (True, False))
        print(f"{name:<15} higher with two trades in {len(up)} laws {' '.join(up)}; lower in {len(down)} {' '.join(down)}")


if __name__ == "__main__":
    read(atlas.connect())
