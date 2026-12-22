"""Branch F: does a larger mind change the world, or win against a smaller one?

    python3.12 lab/minds.py worlds     F1: the same laws with different minds, side by side
    python3.12 lab/minds.py rivals     F2: which kind spreads when two share a world
    python3.12 lab/minds.py pace       F3: how many worlds of the original law die out, by mind and pace
"""
import statistics, sys
import atlas
from export import ratio

LAWS = (("321213222", 0), ("101103201", 8), ("212303200", 0))
KINDS = (("m0", "u4"), ("m3", "u4"), ("m4", "u4"), ("m5", "u4"), ("m5", "u3"), ("m6", "u4"), ("m6", "u2"))
COMPARED = ((0, 1), (1, 2), (2, 3), (2, 4), (3, 5), (4, 6))
PAIRS = ((0, 3, "u4"), (3, 4, "u4"), (4, 5, "u4"), (5, 6, "u4"), (4, 5, "u63"))
VOTES = range(11, 59)
SIZES = (4096, 16384)
# Slow, middle and fast. A mistake does less in the large net, so it gets twice as many.
PACES = {"m2": (5, 4, 3), "m4": (5, 4, 3), "m5": (4, 3, 2)}
READINGS = {"agents": lambda r: r["agents"], "links per agent": lambda r: r.get("links_per_agent", 0),
            "loops per agent": lambda r: r.get("loops_per_agent", 0), "clumping": lambda r: ratio(r) or 0}


def named(law, mind):
    """Where a law has no signals a listener is a mind that remembers."""
    return "m2" if mind == "m3" and law[3] in "01" else mind


def contest(law, game, one, other, rate, seed):
    one, other = (named(law, f"m{k}")[1:] for k in (one, other))
    return f"{law}-g{game}-m{one}-{rate}-t4096-s{seed}-r{other}"


def paces(tokens, mind=None, u=None):
    return [f"321213222-g0-{m}-u{v}-t{tokens}-s{s}" for m, us in PACES.items() for v in us for s in range(7, 19) if mind in (None, m) and u in (None, v)]


def differ(a, b):
    """Medians a fifth apart, and at most 5 of the 36 pairs the other way (ties are half)."""
    x, y = statistics.median(a), statistics.median(b)
    if max(x, y) < 1.2 * min(x, y) or x == y:
        return False
    low, high = (a, b) if x < y else (b, a)
    return sum((p > q) + (p == q) / 2 for p in low for q in high) <= 5


def worlds(db):
    # Some of these worlds were played for branch A already.
    played = {r["address"]: r for branch in "AF" for r in atlas.finished(db, branch) if r["steps"] == 4096}
    runs = {a: r["readings"] for a, r in played.items()}
    found = {}
    for law, game in LAWS:
        for tokens in (4096, 16384):
            rows = [[runs.get(f"{law}-g{game}-{named(law, mind)}-{rate}-t{tokens}-s{s}") for s in range(1, 7)] for mind, rate in KINDS]
            print(f"\n{law}, {tokens:,} tokens" + " " * 8 + "".join(f"{name:>18}" for name in READINGS) + "   kinds of mind  died out")
            for (mind, rate), row in zip(KINDS, rows):
                if None in row:
                    print(f"  {mind}-{rate:<4} not played")
                    continue
                cells = [[f(x) for x in row] for f in READINGS.values()]
                print(f"  {mind}-{rate:<4}" + " " * 18 + "".join(f"{statistics.median(c):>18,.2f}" for c in cells) + f"{statistics.median(x['strategies'] for x in row):>14,.0f}"
                      + f"{sum(x['agents'] < 8 for x in row):>10}/{len(row)}")
            for i, j in COMPARED:
                if None in rows[i] + rows[j]:
                    continue
                for name, f in READINGS.items():
                    if differ([f(x) for x in rows[i]], [f(x) for x in rows[j]]):
                        found.setdefault((i, j, name), []).append((law, tokens))
    print("\ndifferences")
    for (i, j, name), where in sorted(found.items()):
        counts = len({law for law, _ in where}) >= 2 or len(where) >= 2
        print(f"  {'-'.join(KINDS[i])} and {'-'.join(KINDS[j])}, {name}: " + ", ".join(f"{law} at {t:,}" for law, t in where) + ("   counts" if counts else ""))


def rivals(db):
    runs = {r["address"]: r["readings"] for r in atlas.finished(db, "F")}
    print("wins of the second kind of 48, worlds not settled after 1,024 steps in brackets")
    print(" " * 12 + "".join(f"{f'm{a} / m{b} {u}':>18}" for a, b, u in PAIRS))
    for law, game in LAWS:
        cells = []
        for one, other, rate in PAIRS:
            shares = [runs[a].get("rival_agents") for s in VOTES if (a := contest(law, game, one, other, rate, s)) in runs]
            wins, open_ = sum(s > 0.5 for s in shares), sum(0 < s < 1 for s in shares)
            cells.append(f"{wins}/{len(shares)} ({open_})")
        print(f"{law:<12}" + "".join(f"{c:>18}" for c in cells))


def pace(db):
    left = {r["address"]: r["readings"]["agents"] for r in atlas.finished(db, "F") if r["steps"] == 4096}
    print("worlds of 24 that died out        slow      middle        fast     (4,096 + 16,384 tokens)")
    for mind, us in PACES.items():
        cells = []
        for u in us:
            dead = [sum(left[a] < 8 for a in paces(tokens, mind, u) if a in left) for tokens in SIZES]
            missing = sum(a not in left for tokens in SIZES for a in paces(tokens, mind, u))
            cells.append(f"{sum(dead)} ({dead[0]}+{dead[1]})" + (f" -{missing}" if missing else ""))
        print(f"  {mind:<24}" + "".join(f"{c:>12}" for c in cells))


if __name__ == "__main__":
    globals()[sys.argv[1]](atlas.connect())
