"""Judges growth: does a law's clumping, over that of its random twin, rise with the size of the world?

    python3.12 lab/growth.py screen      the first screen of branch A, by the rule written in tree/A-growing.md
    python3.12 lab/growth.py again       the second look, by its own rule
    python3.12 lab/growth.py digits      the three laws with loops, each of B, H and X changed alone
    python3.12 lab/growth.py original    the original's law, each digit changed alone
    python3.12 lab/growth.py local       local rules in its place: the three laws with each local trial
    python3.12 lab/growth.py fresh       the best local rule with six new seeds
    python3.12 lab/growth.py x3          X 3 at two other mutation rates, and the original with X 0 to 3
    python3.12 lab/growth.py larger      X 3 up to 262,144 tokens
    python3.12 lab/growth.py small       X 1, 2 and 3 from a large ring and from 32 founders
    python3.12 lab/growth.py ten         the ten laws of A2 from a large ring and from 32 founders
    python3.12 lab/growth.py longer      seven of them from both starts, after 4,096 steps
    python3.12 lab/growth.py onward      the six laws that keep growing, four times larger
    python3.12 lab/growth.py trials      why the largest piece matters: each law with loops beside its two trials
"""
import collections, random, statistics, sys
import atlas
from export import ratio
from number import change, law as law_of, name as numbered, nine, read

LETTERS = "CDFPBHXLK"
LOOPS = ("C1F1P1-B0H3-X2-L0K1", "C2D1F2P3-B0H3-X2-L0K0", "C3D2F1P3-B0H3-X2-L2K1")
# The other seven laws of A2 that kept growing from the large ring.
TREES = ("C1F3P3-B1H0-X1-L1K0", "C2D1F0P3-B2H1-X0-L2K0", "C2D1F0P3-B2H1-X1-L0K0", "C3D1F2P2-B2H0-X1-L3K0", "C3D2F3P2-B2H0-X1-L2K0", "C3D2F2P2-B0H2-X1-L3K2", "C1F1P0-B2H2-X1-L3K1")
# Of these, the ones that had not settled after 1,024 steps.
UNSETTLED = ("C2D1F0P3-B2H1-X0-L2K0", "C2D1F0P3-B2H1-X1-L0K0", "C3D1F2P2-B2H0-X1-L3K0", "C3D2F2P2-B0H2-X1-L3K2")


def by_law(db, branch, rate="Mu4", steps=1024):
    """Runs by law, then by tokens and seed. The same worlds at other mutation rates (A4) or played longer (A14) are kept apart."""
    out = collections.defaultdict(dict)
    for run in atlas.finished(db, branch):
        if read(run["address"]).get("Mu", "4") == rate[2:] and run["steps"] == steps:
            out[run["law"]][run["tokens"], run["seed"]] = run
    return out


def passes(small, large):
    """Lives with 500 agents at both sizes, clumps twice as much as its twin, and 1.4 times more so than when small."""
    if any(r["ending"] == "dead" or r["readings"]["agents"] < 500 for r in (small, large)):
        return False
    a, b = ratio(small["readings"]), ratio(large["readings"])
    return bool(a and b and b >= 2 and b / a >= 1.4)


def screen(db):
    laws = {law: (r[4096, 1], r[16384, 1]) for law, r in by_law(db, "A").items() if (4096, 1) in r and (16384, 1) in r}
    won = {law for law, pair in laws.items() if passes(*pair)}
    large = sum(1 for pair in laws.values() if all(r["ending"] != "dead" and r["readings"]["agents"] >= 500 for r in pair))
    print(f"{len(laws)} laws, {large} live with 500 agents at both sizes, {len(won)} pass ({100 * len(won) / len(laws):.1f}%)\n")
    print("share that passes, by digit and option")
    for k, letter in enumerate(LETTERS):
        cells = []
        for option in sorted({nine(law)[k] for law in laws}):
            group = [law for law in laws if nine(law)[k] == option]
            cells.append(f"{option}: {sum(l in won for l in group):>2}/{len(group):<3}")
        print(f"  {letter}  " + "   ".join(cells))
    print("\nlaw        agents       links/agent  clumping over twin   order  clustering  dimension  hub    end")
    for law in sorted(won, key=lambda l: -ratio(laws[l][1]["readings"])):
        a, b = (r["readings"] for r in laws[law])
        print(f"{law}  {a['agents']:>5.0f} {b['agents']:>6.0f}  {b['links_per_agent']:>6.2f}     {ratio(a):>6.2f} {ratio(b):>7.2f}      {b.get('order', float('nan')):>5.2f}  {b['clustering']:>6.3f}   {b['dimension']:>6.2f}   {b['top_hub']:.3f}  {laws[law][1]['ending']}")


def again(db, sizes=(4096, 16384, 65536), seeds=(2, 3, 4)):
    """Keeps growing: the median over the seeds rises at both steps up in size, and is at least 2 at the end."""
    grew = 0
    rows = []
    for law, r in by_law(db, "A").items():
        if not all((t, s) in r for t in sizes for s in seeds):
            continue
        # A world that died has no structure left: it counts as 0.
        cells = [[ratio(r[t, s]["readings"]) or 0 if r[t, s]["ending"] != "dead" else 0 for s in seeds] for t in sizes]
        a, b, c = (statistics.median(x) for x in cells)
        keeps = c >= 2 and a < b < c
        grew += keeps
        links = statistics.median(r[sizes[-1], s]["readings"].get("links_per_agent", 0) for s in seeds)
        rows.append((c, f"{law}  {a:6.2f} {b:6.2f} {c:6.2f}  {'grows' if keeps else '     '}  links {links:.2f}   " + "  ".join("/".join(f"{v:.1f}" for v in x) for x in cells)))
    print(f"{len(rows)} laws with all nine worlds, {grew} keep growing\n\nlaw         4,096 16,384 65,536")
    for _, line in sorted(rows, reverse=True):
        print(line)


def table(db, branch, bases, places, sizes=(4096, 16384, 65536), seeds=(2, 3, 4)):
    """Median clumping over the twin, by law; a world that died counts as 0."""
    from design import changed
    runs = by_law(db, branch)
    for base in bases:
        print("\nlaw         4,096 16,384 65,536         links/agent  died")
        for law in changed(base, places):
            r = [[runs[law].get((t, s)) for s in seeds] for t in sizes]
            if not all(x for row in r for x in row):
                print(f"{law}  not finished")
                continue
            dead = sum(x["ending"] == "dead" for row in r for x in row)
            a, b, c = (statistics.median(0 if x["ending"] == "dead" else ratio(x["readings"]) or 0 for x in row) for row in r)
            links = statistics.median(x["readings"].get("links_per_agent", 0) for x in r[-1])
            what = "as it is" if law == base else ", ".join(f"{LETTERS[k]} {nine(base)[k]} to {nine(law)[k]}" for k in range(9) if nine(law)[k] != nine(base)[k])
            print(f"{law}  {a:6.2f} {b:6.2f} {c:6.2f}  {'grows' if c >= 2 and a < b < c else '     '}  {links:6.2f}      {dead}/9   {what}")


def put(law, rule):
    """The law with a local rule in the place of X. Trial 7 became X 3; the others stand behind the law, with the digit they build on."""
    answer, trial = {"6": ("0", "-Xt6"), "7": ("3", "")}.get(rule, ("1", f"-Xt{rule}"))
    return change(law, X=answer) + trial


def beside(db, groups, sizes=(4096, 16384, 65536), seeds=(2, 3, 4), branch="A", rate="Mu4", steps=1024):
    """Laws side by side: median clumping over the twin at every size played, and what the largest worlds look like."""
    runs = by_law(db, branch, rate, steps)
    print(f"\nbranch {branch}, mutation rate {rate}, {steps:,} steps")
    for group in groups:
        print("\nlaw            " + "".join(f"{t:>8,}" for t in sizes) + "        seeds at the largest          links/agent      agents  hub    died   distance, by size   loops, by size   centres, by size")
        for law in map(law_of, group):
            played = runs[law]
            r = {t: [played[t, s] for s in seeds if (t, s) in played] for t in sizes}
            r = {t: x for t, x in r.items() if len(x) == len(seeds)}
            if not r:
                print(f"{law:<14} not played")
                continue
            cells = {t: [0 if x["ending"] == "dead" else ratio(x["readings"]) or 0 for x in row] for t, row in r.items()}
            last = max(r)
            m = [statistics.median(c) for c in cells.values()]
            grows = "grows" if m[-1] >= 2 and len(m) == len(sizes) and all(a < b for a, b in zip(m, m[1:])) else ""
            mid = lambda key: statistics.median(x["readings"].get(key, 0) for x in r[last])
            print(f"{law:<14} " + "".join(f"{statistics.median(cells[t]):8.1f}" if t in cells else "       -" for t in sizes)
                  + f" {grows:<5}  {'/'.join(f'{v:.1f}' for v in cells[last]):<27} {mid('links_per_agent'):8.2f}  {mid('agents'):10,.0f}    {mid('top_hub'):.3f}  {sum(x['ending'] == 'dead' for row in r.values() for x in row)}/{sum(map(len, r.values()))}   "
                  + " ".join(f"{statistics.median(x['readings'].get('distance', 0) for x in row):.0f}" for row in r.values())
                  + "   " + " ".join(f"{statistics.median(x['readings'].get('links', 0) - x['readings']['agents'] + 1 for x in row):.0f}" for row in r.values())
                  # Counted only since A8: older worlds have none.
                  + "   " + " ".join(f"{statistics.median(c):.0f}" if None not in (c := [x["readings"].get("centres_64") for x in row]) else "-" for row in r.values()))


def x3(db):
    for rate in ("Mu2", "Mu6"):
        beside(db, [[put(law, "7") for law in LOOPS]], rate=rate)
    beside(db, [[change("C3D2F1P2-B1H3-X2-L2K2", X=x) for x in "0123"]], branch="B")


def ten(db):
    beside(db, [[law, law + "-Rf32"] for law in TREES])
    beside(db, [[law + "-Rf32" for law in LOOPS]], seeds=range(5, 11))
    beside(db, [[law + "-Rf32" for law in LOOPS]], seeds=range(2, 11))


def longer(db):
    beside(db, [[law, law + "-Rf32"] for law in UNSETTLED + LOOPS], steps=4096)
    beside(db, [["C2D1F0P3-B2H1-X1-L0K0-R0f32"]], seeds=range(5, 11))
    beside(db, [["C3D2F1P3-B0H3-X2-L2K1", "C3D2F1P3-B0H3-X2-L2K1-R0f32"]], seeds=range(5, 11), steps=4096)


# C1F1P1-B0H3-X2-L0K0 is left out: it plays the same worlds as C1F1P1-B0H3-X2-L0K1.
# The laws that keep growing from both starts after 4,096 steps, up to 65,536 tokens (A14, E2, E3).
GROWING = ("C1F1P1-B0H3-X2-L0K1", "C2D1F2P3-B0H3-X2-L0K0", "C2D1F1P1-B0H3-X2-L1K1", "C2D1F3P2-B0H3-X2-L0K0", "C3D2F2P1-B0H3-X2-L0K0", "C3D2F2P1-B0H3-X2-L1K0")


def plain(law, tokens, seed, start=""):
    """The address of a law with the usual game, mind and rate of change."""
    return numbered(f"{law}-M3-T{tokens}-S{seed}{start}")


def onward(db):
    """Goes on: from both starts the median at 262,144 tokens is at least 1.2 times that at 65,536."""
    runs = {r["address"]: r for branch in "ACEF" for r in atlas.finished(db, branch) if r["steps"] == 4096}
    print("law        start   4,096  16,384  65,536 262,144   seeds at the largest                 agents  links/agent    hub  distance  stopped")
    luck = random.Random(1)
    for law in GROWING:
        steps, seeds = [], []
        for start in ("", "-Rf32"):
            row = {t: [r for s in range(1, 23) if (r := runs.get(plain(law, t, s, start)))] for t in (4096, 16384, 65536, 262144)}
            m = {t: statistics.median(0 if r["ending"] == "dead" else ratio(r["readings"]) or 0 for r in v) for t, v in row.items() if v}
            last = row[262144]
            if len(last) < 6:
                print(f"{law}  {len(last)} of 6 played")
                continue
            steps.append(m[262144] / m[65536])
            seeds.append([[ratio(r["readings"]) or 0 for r in row[t]] for t in (65536, 262144)])
            mid = lambda key: statistics.median(r["readings"].get(key, 0) or 0 for r in last)
            print(f"{law}  {start or 'ring':<5}" + "".join(f"{v:8.1f}" for v in m.values()) + "   " + f"{'/'.join(f'{ratio(r["readings"]) or 0:.0f}' for r in last):<32}" + f"{mid('agents'):10,.0f}{mid('links_per_agent'):13.2f}{mid('top_hub'):7.3f}{mid('distance'):10.0f}{sum(r['ending'] == 'still' for r in last):>7}/{len(last)}   x{steps[-1]:.2f}")
        if len(steps) == 2:
            # The seeds drawn again by chance, from those that were played: how often would the law still go on?
            again = lambda v: statistics.median(luck.choices(v, k=len(v)))
            still = sum(all(again(large) >= 1.2 * again(small) for small, large in seeds) for _ in range(4000)) / 4000
            print(f"           {'goes on' if min(steps) >= 1.2 else 'does not go on'}, and in {100 * still:.0f} of 100 cases with seeds drawn again")


if __name__ == "__main__":
    {"onward": onward,
     "screen": screen, "again": again,
     "digits": lambda db: table(db, "A", LOOPS, (4, 5, 6)),
     "local": lambda db: beside(db, [[law] + [put(law, d) for d in "34567"] for law in LOOPS]),
     "fresh": lambda db: beside(db, [[put(law, "7")] for law in LOOPS], seeds=range(5, 11)),
     "x3": x3, "ten": ten, "longer": longer,
     "larger": lambda db: beside(db, [[put(law, "7") for law in LOOPS]], (4096, 16384, 65536, 262144), (5, 6, 7)),
     "small": lambda db: beside(db, [[change(law, X=x) + start for start in ("", "-Rf32") for x in "123"] for law in LOOPS]),
     "trials": lambda db: beside(db, [[law, law + "-Xt1", law + "-Xt2"] for law in LOOPS]),
     "original": lambda db: table(db, "B", ("C3D2F1P2-B1H3-X2-L2K2",), range(9))}[sys.argv[1]](atlas.connect())
