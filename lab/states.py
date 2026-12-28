"""Branch K, experiment K3: where pieces meet, is there a critical rate, and are there two states side by side?

    python3.12 lab/states.py first          K2 again, but each start by itself (read after the result)
    python3.12 lab/design.py meet-states    asks for the worlds of K3
    python3.12 lab/states.py                reads them
"""
import random, statistics, sys
import atlas, forecast, meet

LAWS, SEEDS = ("C4F3P1-B0H3-X2-L4K0", "C4F3P1-B0H3-X2-L0K0"), range(4, 10)
RATES, SIZES = (16384, 24576, 28672, 32768, 36864, 40960, 49152), (4096, 16384, 65536)  # From the ring, 4,096 steps.
LATER, SMALLER, LONG = (32768, 49152, 65536), (4096, 16384), 16384  # From both starts, four times longer.
WIDER, FLAT, ROOMY = 1.4, 1.3, 3


def wanted():
    for tokens in SIZES:
        for law in LAWS:
            for rate in RATES:
                for seed in SEEDS:
                    yield tokens, meet.address(law, rate, tokens, seed, ""), 4096
    for tokens in SMALLER:
        for law in LAWS:
            for rate in LATER:
                for start in forecast.STARTS:
                    for seed in SEEDS:
                        yield tokens, meet.address(law, rate, tokens, seed, start), LONG


def held(r, tokens):
    """Tokens that an agent holds, on average. The others lie on the ground."""
    return (1 - r["on_ground"]) * tokens / r["all_agents"]


def load(db):
    return {(r["address"], r["steps"]): r["readings"] for r in atlas.finished(db, "K")}


def first(db):
    seen, mid = load(db), statistics.median
    print("K2, each start by itself, the middle of three seeds. Others: the piece of an agent outside the largest one.")
    for law in LAWS:
        for start in forecast.STARTS:
            print(f"\n{law} {'32 founders' if start else 'ring'}\nof 100   share of the largest, 4,096 and 16,384   others          tokens held by an agent")
            for rate in meet.RATES:
                rows = [[seen[meet.address(law, rate, t, s, start), 4096] for s in meet.SEEDS] for t in meet.SIZES]
                a, b = ([mid(r[k] for r in row) for row in rows] for k in ("largest_piece", "others_typical"))
                print(f"{rate / 655.36:6.1f}   {a[0]:5.2f} {a[1]:5.2f}                              {b[0]:5.1f} {b[1]:5.1f}     " + "  ".join(f"{mid(held(r, t) for r in row):5.1f}" for t, row in zip(meet.SIZES, rows)))


def read(db):
    seen, mid = load(db), statistics.median
    for law in LAWS:
        print(f"\n{law}, from the ring, 4,096 steps, middle of six seeds\nof 100   share of the largest piece       others: an agent's piece has     times")
        others = {}
        for rate in RATES:
            rows = [[seen.get((meet.address(law, rate, t, s, ""), 4096)) for s in SEEDS] for t in SIZES]
            if any(r is None for row in rows for r in row):
                print(f"{rate / 655.36:6.2f}   not finished")
                continue
            share, others[rate] = ([mid(r[k] for r in row) for row in rows] for k in ("largest_piece", "others_typical"))
            o = others[rate]
            print(f"{rate / 655.36:6.2f}   " + " ".join(f"{x:6.3f}" for x in share) + "         " + " ".join(f"{x:7.1f}" for x in o) + f"     {o[1] / o[0]:5.2f} {o[2] / o[1]:5.2f}")
        if len(others) == len(RATES):
            top = max(RATES, key=lambda r: others[r][2])
            o = others[top]
            yes = top not in (RATES[0], RATES[-1]) and min(o[1] / o[0], o[2] / o[1]) >= WIDER and all(others[r][2] < FLAT * others[r][1] for r in (RATES[0], RATES[-1]))
            print(f"the others are largest at {top / 655.36:.2f}" + ("   A CRITICAL RATE" if yes else ""))
            # Seeds drawn again by chance: where are the others largest then, and how much do they grow from the smallest to the largest world?
            luck, tops, growth = random.Random(1), {}, []
            cell = {r: [[seen[meet.address(law, r, t, s, ""), 4096]["others_typical"] for s in SEEDS] for t in SIZES] for r in RATES}
            for _ in range(4000):
                o = {r: [mid(luck.choices(row, k=len(row))) for row in cell[r]] for r in RATES}
                best = max(RATES, key=lambda r: o[r][2])
                tops[best] = tops.get(best, 0) + 1
                growth.append(o[best][2] / o[best][0])
            growth.sort()
            print("seeds drawn again, largest at: " + ", ".join(f"{r / 655.36:.2f} in {n / 40:.0f}%" for r, n in sorted(tops.items())) + f". Growth there from {SIZES[0]:,} to {SIZES[2]:,} tokens: {growth[2000]:.1f} times, 9 of 10 between {growth[200]:.1f} and {growth[3800]:.1f}")
    print(f"\nboth starts after {LONG:,} steps. Roomy: an agent holds {ROOMY} tokens or more. Each world: tokens held, share of the largest piece")
    for law in LAWS:
        for rate in LATER:
            for t in SMALLER:
                rows = [[seen.get((meet.address(law, rate, t, s, start), LONG)) for s in SEEDS] for start in forecast.STARTS]
                if any(r is None for row in rows for r in row):
                    print(f"{law} {rate / 655.36:5.0f} {t:6,}  not finished")
                    continue
                print(f"{law} {rate / 655.36:5.0f} {t:6,}  roomy: " + ", ".join(f"{sum(held(r, t) >= ROOMY for r in row)} of {len(row)} from {name}" for row, name in zip(rows, ("the ring", "32 founders")))
                      + "   " + " | ".join(" ".join(f"{held(r, t):.1f}/{r['largest_piece']:.2f}" for r in row) for row in rows))


if __name__ == "__main__":
    (first if "first" in sys.argv else read)(atlas.connect())
