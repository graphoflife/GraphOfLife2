"""Branch I: does a world without fights grow, where food runs downhill?

    python3.12 lab/flow.py draw      I1: draws the laws, evenly over all with C 4 and from the corner that looks best
    python3.12 lab/flow.py           I1: which of them grow, and are their networks still alive?
    python3.12 lab/flow.py settled   I4: the eight laws after 16,384 steps; are their worlds finished, and do they still grow?
    python3.12 lab/flow.py rates     I2: do the eight that grow do so at other rates too, and I3: four times larger?
"""
import random, statistics, sys
import atlas, forecast

# Read off the seven laws that grow in branch E and one look at seed 99.
corner = lambda law: law[3] in "13" and law[4] == "0" and law[5] in "34" and law[6] == "2"
# Rises with seed 99. The first look, so they are kept apart from the laws nobody has played.
SEEN = ("402103200", "403103200", "403103240", "403104200")
# The older world itself, as near as the digits come: what wears off feeds the neighbours (F 3), or its own place (F 2).
OLD = ("402011160", "403011160")
# All others that were looked at with seed 99 while the rule was built. None of them is drawn.
LOOKED = ("402103240", "402104200", "403003200", "403100200", "403101200", "403102200", "403103000", "403103100", "403103210", "403103220",
    "403103300", "403104240", "403113200", "403303240")


def draw():
    from design import laws, spread
    pool = [law for law in laws() if law[0] == "4" and law not in SEEN + OLD + LOOKED]
    for name, group, n, luck in (("CORNER", corner, 17, 7), ("EVEN", lambda law: not corner(law), 17, 8)):
        some = [law for law in pool if group(law)]
        print(f"# {len(some)} laws to draw from\n{name} = {tuple(sorted(spread(some, n, luck)))}")


# Drawn on 22 December 2026, before any of them was played.
CORNER = ("402103210", "402103220", "402103260", "402104240", "402104250", "402303240", "402304200", "402304230", "403103230", "403103270",
    "403104220", "403104230", "403303250", "403303270", "403304200", "403304210", "403304260")
EVEN = ("402003100", "402011370", "402110010", "402204220", "402214130", "402300360", "402304010", "402314240", "403002200", "403011030",
    "403100340", "403111260", "403113120", "403203050", "403212170", "403302350", "403313270")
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
    stay = [law for law in CORNER if law[7] in "0246"]
    print(f"in the corner: {sum(won[law] for law in stay)} of the {len(stay)} laws in which links do not step on, {sum(won[law] for law in CORNER if law not in stay)} of the {len(CORNER) - len(stay)} others")
    print(f"so many in the corner or more by luck alone: {forecast.by_luck(sum(won[l] for l in CORNER), len(CORNER), sum(won[l] for l in EVEN), len(EVEN)):.4f}")


GROW = ("402103220", "402314240", "402303240", "403103240", "402104240", "403104200", "402103200", "403103200")
# One rate is changed at a time: tokens wear off twice as fast or half as fast, copies change twice as often or half as often.
RATES = {"tokens wear off with 1 in 16": ("u4", "-w4"), "tokens wear off with 1 in 64": ("u4", "-w6"),
    "1 copy in 8 changes": ("u3", ""), "1 copy in 32 changes": ("u5", "")}
SEEDS, LARGEST = range(1, 7), 262144
HALF = 5  # At each rate so many of the eight laws must grow.


def other(law, tokens, seed, start, change="u4", wear=""):
    return forecast.address(law, tokens, seed, start).replace("-u4-", f"-{change}-") + wear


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
    for name, rate in {"as before: tokens wear off with 1 in 32, 1 copy in 16 changes": ("u4", ""), **RATES}.items():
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
