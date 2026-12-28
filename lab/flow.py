"""Branch I: does a world without fights grow, where food runs downhill?

    python3.12 lab/flow.py draw      I1: draws the laws, evenly over all with C 4 and from the corner that looks best
    python3.12 lab/flow.py           I1: which of them grow, and are their networks still alive?
    python3.12 lab/flow.py settled   I4: the eight laws after 16,384 steps; are their worlds finished, and do they still grow?
    python3.12 lab/flow.py rates     I2: do the eight that grow do so at other rates too, and I3: four times larger?
"""
import random, statistics, sys
import atlas, forecast
from number import digit, name as numbered

# Read off the seven laws that grow in branch E and one look at seed 99.
corner = lambda law: digit(law, "P") in "13" and digit(law, "B") == "0" and digit(law, "H") in "34" and digit(law, "X") == "2"
# Rises with seed 99. The first look, so they are kept apart from the laws nobody has played.
SEEN = ("C4F2P1-B0H3-X2-L0K0", "C4F3P1-B0H3-X2-L0K0", "C4F3P1-B0H3-X2-L4K0", "C4F3P1-B0H4-X2-L0K0")
# The older world itself, as near as the digits come: what wears off feeds the neighbours (F 3), or its own place (F 2).
OLD = ("C4F2P0-B1H1-X1-L6K0", "C4F3P0-B1H1-X1-L6K0")
# All others that were looked at with seed 99 while the rule was built. None of them is drawn.
LOOKED = ("C4F2P1-B0H3-X2-L4K0", "C4F2P1-B0H4-X2-L0K0", "C4F3P0-B0H3-X2-L0K0", "C4F3P1-B0H0-X2-L0K0", "C4F3P1-B0H1-X2-L0K0", "C4F3P1-B0H2-X2-L0K0", "C4F3P1-B0H3-X0-L0K0", "C4F3P1-B0H3-X1-L0K0", "C4F3P1-B0H3-X2-L1K0", "C4F3P1-B0H3-X2-L2K0",
    "C4F3P1-B0H3-X3-L0K0", "C4F3P1-B0H4-X2-L4K0", "C4F3P1-B1H3-X2-L0K0", "C4F3P3-B0H3-X2-L4K0")


def draw():
    from design import laws, spread
    pool = [law for law in laws() if digit(law, "C") == "4" and law not in SEEN + OLD + LOOKED]
    for name, group, n, luck in (("CORNER", corner, 17, 7), ("EVEN", lambda law: not corner(law), 17, 8)):
        some = [law for law in pool if group(law)]
        print(f"# {len(some)} laws to draw from\n{name} = {tuple(sorted(spread(some, n, luck)))}")


# Drawn on 22 December 2026, before any of them was played.
CORNER = ("C4F2P1-B0H3-X2-L1K0", "C4F2P1-B0H3-X2-L2K0", "C4F2P1-B0H3-X2-L6K0", "C4F2P1-B0H4-X2-L4K0", "C4F2P1-B0H4-X2-L5K0", "C4F2P3-B0H3-X2-L4K0", "C4F2P3-B0H4-X2-L0K0", "C4F2P3-B0H4-X2-L3K0", "C4F3P1-B0H3-X2-L3K0", "C4F3P1-B0H3-X2-L7K0",
    "C4F3P1-B0H4-X2-L2K0", "C4F3P1-B0H4-X2-L3K0", "C4F3P3-B0H3-X2-L5K0", "C4F3P3-B0H3-X2-L7K0", "C4F3P3-B0H4-X2-L0K0", "C4F3P3-B0H4-X2-L1K0", "C4F3P3-B0H4-X2-L6K0")
EVEN = ("C4F2P0-B0H3-X1-L0K0", "C4F2P0-B1H1-X3-L7K0", "C4F2P1-B1H0-X0-L1K0", "C4F2P2-B0H4-X2-L2K0", "C4F2P2-B1H4-X1-L3K0", "C4F2P3-B0H0-X3-L6K0", "C4F2P3-B0H4-X0-L1K0", "C4F2P3-B1H4-X2-L4K0", "C4F3P0-B0H2-X2-L0K0", "C4F3P0-B1H1-X0-L3K0",
    "C4F3P1-B0H0-X3-L4K0", "C4F3P1-B1H1-X2-L6K0", "C4F3P1-B1H3-X1-L2K0", "C4F3P2-B0H3-X0-L5K0", "C4F3P2-B1H2-X1-L7K0", "C4F3P3-B0H2-X3-L5K0", "C4F3P3-B1H3-X2-L7K0")
LAWS = CORNER + EVEN + SEEN + OLD
GROUPS = {"the corner": CORNER, "evenly over all": EVEN, "risen with seed 99": SEEN, "the older world": OLD}


def read(db):
    seen, won, luck = forecast.cells(db, "I"), {}, random.Random(1)
    # The seeds drawn again by chance, from those that were played: how often would the law still grow?
    again = lambda v: statistics.median(luck.choices(v, k=len(v)))
    def firm(law):
        rows = [[[seen[law, start, t, s][0] or 0 for s in range(1, 7)] for t in forecast.SIZES] for start in forecast.STARTS]
        return sum(all(forecast.rises([again(v) for v in row]) for row in rows) for _ in range(4000)) / 40
    print("Median clumping over the twin at 4,096, 16,384 and 65,536 tokens. The other columns: the largest size, both starts together.")
    for title, group in GROUPS.items():
        print(f"\n{title}\nlaw         from the ring              from 32 founders           links/agent   agents   largest hub   births   age  distance")
        for law in group:
            six = all((law, start, t, s) in seen for start in forecast.STARTS for t in forecast.SIZES for s in range(4, 7))
            seeds = range(1, 7) if six else range(1, 4)
            both = [forecast.medians(seen, law, start, seeds) for start in forecast.STARTS]
            sizes = min(map(len, both))
            won[law] = sizes == 3 and all(map(forecast.rises, both))
            last = [seen[law, start, forecast.SIZES[sizes - 1], s][1] for start in forecast.STARTS for s in seeds] if sizes else []
            mid = lambda key: statistics.median(r.get(key, 0) for r in last) if last else 0
            print(f"{law}  " + "  ".join(f"{' '.join(f'{v:7.1f}' for v in m):<25}" for m in both)
                  + f"  {mid('links_per_agent'):6.2f}  {mid('agents'):9,.0f}   {mid('top_hub'):8.3f}      {mid('births'):.4f}  {mid('median_age'):5,.0f}  {mid('distance'):6.0f}     "
                  + ("not finished" if sizes < 2 else "grows" if won[law] else "") + (f"  (six seeds; {firm(law):.0f} of 100 when drawn again)" if six else ""))
    print("\ngrow from both starts: " + ", ".join(f"{sum(won[law] for law in group)} of {len(group)} {title}" for title, group in GROUPS.items()))
    stay = [law for law in CORNER if digit(law, "L") in "0246"]
    print(f"in the corner: {sum(won[law] for law in stay)} of the {len(stay)} laws in which links do not step on, {sum(won[law] for law in CORNER if law not in stay)} of the {len(CORNER) - len(stay)} others")
    print(f"so many in the corner or more by luck alone: {forecast.by_luck(sum(won[l] for l in CORNER), len(CORNER), sum(won[l] for l in EVEN), len(EVEN)):.4f}")


GROW = ("C4F2P1-B0H3-X2-L2K0", "C4F2P3-B1H4-X2-L4K0", "C4F2P3-B0H3-X2-L4K0", "C4F3P1-B0H3-X2-L4K0", "C4F2P1-B0H4-X2-L4K0", "C4F3P1-B0H4-X2-L0K0", "C4F2P1-B0H3-X2-L0K0", "C4F3P1-B0H3-X2-L0K0")
# One rate is changed at a time: tokens wear off twice as fast or half as fast, copies change twice as often or half as often.
RATES = {"tokens wear off with 1 in 16": ("Mu4", "-Cw4"), "tokens wear off with 1 in 64": ("Mu4", "-Cw6"),
    "1 copy in 8 changes": ("Mu3", ""), "1 copy in 32 changes": ("Mu5", "")}
SEEDS, LARGEST = range(1, 7), 262144
HALF = 5  # At each rate so many of the eight laws must grow.


def other(law, tokens, seed, start, change="Mu4", wear=""):
    return numbered(f"{forecast.address(law, tokens, seed, start)}-{change}{wear}")


def rates_wanted():
    """First the small worlds, so that something can be read early."""
    for tokens in forecast.SIZES:
        for change, wear in RATES.values():
            for law in GROW:
                for start in forecast.STARTS:
                    for seed in SEEDS:
                        yield tokens, other(law, tokens, seed, start, change, wear)
    for law in GROW:
        for start in forecast.STARTS:
            for seed in SEEDS:
                yield LARGEST, other(law, LARGEST, seed, start)


def rates(db):
    from export import ratio
    seen = {r["address"]: (0 if r["ending"] == "dead" else ratio(r["readings"]) or 0) for r in atlas.finished(db, "I") if r["steps"] == 4096}
    def row(law, start, sizes, *rate):
        out = []
        for t in sizes:
            v = [seen.get(other(law, t, s, start, *rate)) for s in SEEDS]
            if None in v:
                break
            out.append(statistics.median(v))
        return out
    count, enough = dict.fromkeys(GROW, 0), []
    for name, rate in {"as before: tokens wear off with 1 in 32, 1 copy in 16 changes": ("Mu4", ""), **RATES}.items():
        won = []
        print(f"\n{name}\nlaw         from the ring              from 32 founders")
        for law in GROW:
            both = [row(law, start, forecast.SIZES, *rate) for start in forecast.STARTS]
            whole = min(map(len, both)) == 3
            if whole and all(map(forecast.rises, both)):
                won.append(law)
            print(f"{law}  " + "  ".join(f"{' '.join(f'{v:7.1f}' for v in m):<25}" for m in both) + ("" if whole else "  not finished") + ("  grows" if law in won else ""))
        print(f"{len(won)} of {len(GROW)} grow")
        if name in RATES:
            enough.append(len(won) >= HALF)
            for law in won:
                count[law] += 1
    print("\ngrow at so many of the four other rates: " + ", ".join(f"{law} {n}" for law, n in count.items()))
    print(f"at each of them at least {HALF} of {len(GROW)}: {'yes' if all(enough) else 'no'}")
    print(f"\nfour times larger: 65,536 and {LARGEST:,} tokens")
    for law in GROW:
        both = [row(law, start, (65536, LARGEST)) for start in forecast.STARTS]
        if min(map(len, both)) < 2:
            print(f"{law}  not finished")
            continue
        times = [b / a for a, b in both]
        print(f"{law}  " + "  ".join(f"{a:7.1f} {b:7.1f}  x{b / a:.2f}   " for a, b in both) + ("goes on" if min(times) >= 1.2 else "does not go on"))


LONG = 16384


def settled_wanted():
    """The step from 4,096 to 65,536 tokens decides, so it is played first."""
    for tokens in forecast.SIZES + (LARGEST,):
        for law in GROW:
            for start in forecast.STARTS:
                for seed in SEEDS:
                    yield tokens, other(law, tokens, seed, start)


def settled(db):
    """Settled: the median number of agents moved by at most a tenth from step 8,192 to the end."""
    import json
    from export import ratio
    sizes, seen, before = forecast.SIZES + (LARGEST,), {}, {}
    for r in atlas.finished(db, "I"):
        if r["steps"] == LONG:
            seen[r["address"]] = (0 if r["ending"] == "dead" else ratio(r["readings"]) or 0, r["readings"]["agents"])
            half = db.execute("select readings from looks where run=? and step=?", (r["id"], LONG // 2)).fetchone()
            before[r["address"]] = json.loads(half[0])["agents"] if half else r["readings"]["agents"]
    grow, on, luck = [], [], random.Random(1)
    again = lambda v: statistics.median(luck.choices(v, k=len(v)))
    print("clumping over the twin after 16,384 steps. In brackets: agents at the end, as a share of those at step 8,192")
    print("law         start  " + "".join(f"{t:>16,}" for t in sizes))
    for law in GROW:
        both = []
        for start in forecast.STARTS:
            row, cells = [], []
            for t in sizes:
                a = [other(law, t, s, start) for s in SEEDS]
                if any(x not in seen for x in a):
                    break
                row.append(statistics.median(seen[x][0] for x in a))
                cells.append(f"{row[-1]:.1f} ({statistics.median(seen[x][1] / before[x] for x in a):.2f})")
            both.append(row)
            print(f"{law}  {start or 'ring':<5}  " + "".join(f"{c:>16}" for c in cells))
        if min(map(len, both)) >= 3 and all(forecast.rises(m[:3]) for m in both):
            grow.append(law)
        if min(map(len, both)) >= 3:
            worlds = [[[seen[other(law, t, s, start)][0] for s in SEEDS] for t in forecast.SIZES] for start in forecast.STARTS]
            still = sum(all(forecast.rises([again(v) for v in w]) for w in worlds) for _ in range(4000)) / 40
            print(f"           grows in {still:.0f} of 100 cases with seeds drawn again")
        if min(map(len, both)) == 4 and all(m[3] >= 1.2 * m[2] for m in both):
            on.append(law)
        if min(map(len, both)) == 4:
            worlds = [[[seen[other(law, t, s, start)][0] for s in SEEDS] for t in (65536, LARGEST)] for start in forecast.STARTS]
            still = sum(all(again(b) >= 1.2 * again(a) for a, b in worlds) for _ in range(4000)) / 40
            print(f"           goes on in {still:.0f} of 100 cases with seeds drawn again")
    print(f"\ngrow from 4,096 to 65,536 tokens: {len(grow)} of {len(GROW)}: {', '.join(grow)}")
    print(f"go on at {LARGEST:,}: {len(on)} of {len(GROW)}: {', '.join(on)}")


if __name__ == "__main__":
    draw() if sys.argv[1:] == ["draw"] else {"rates": rates, "settled": settled}[sys.argv[1]](atlas.connect()) if len(sys.argv) > 1 else read(atlas.connect())
