"""Branch D: does the game on the links shape the network?

    python3.12 lab/games.py             D1: all 51 games in one law, those with a circle beside those without
    python3.12 lab/games.py again       D1, second stage: the three best and three worst games with new seeds, larger, from both starts
"""
import itertools, math, statistics, sys
import atlas
from export import ratio
from number import name as numbered

LAW, SIZES, SEEDS = "C1F1P1-B0H3-X2-L0K1", (4096, 16384), (1, 2, 3)
LARGER, NEW_SEEDS, STARTS = (4096, 16384, 65536), range(4, 10), ("", "-Rf32")
READINGS = ("clumping", "moved", "births", "agents", "links_per_agent", "clustering", "top_hub")


def games():
    """Every game in the order of engine/src/games.rs: who beats whom, as a table of 1, 0 and -1."""
    out = []
    for n in (2, 3, 4):
        pairs = list(itertools.combinations(range(n), 2))
        def code(g, order):
            return sum(3 ** k * (g[order[a]][order[b]] % 3) for k, (a, b) in enumerate(pairs))
        for number in range(3 ** len(pairs)):
            g = [[0] * n for _ in range(n)]
            for k, (a, b) in enumerate(pairs):
                v = (0, 1, -1)[number // 3 ** k % 3]
                g[a][b], g[b][a] = v, -v
            if all(code(g, order) >= number for order in itertools.permutations(range(n))):
                out.append(g)
    return out


def circle(g):
    """Whether some moves beat each other in a circle."""
    left = set(range(len(g)))
    while gone := {a for a in left if not any(g[b][a] == 1 for b in left)}:
        left -= gone
    return bool(left)


def address(game, tokens, seed, start=""):
    return numbered(f"{LAW}-Cg{game}-M2-T{tokens}-S{seed}{start}")


def readings(db):
    out = {}
    for branch in "ACDEF":
        for r in atlas.finished(db, branch):
            if r["steps"] == 4096:
                v = r["readings"]
                out[r["address"]] = {**v, "clumping": ratio(v) or 0 if r["ending"] != "dead" else 0, "ending": r["ending"]}
    return out


def middle(seen, game, tokens, key, seeds=SEEDS, start=""):
    row = [seen.get(address(game, tokens, s, start)) for s in seeds]
    return None if None in row else statistics.median(r.get(key, 0) or 0 for r in row)


def ranked(seen):
    """Games by clumping at 16,384 tokens, best first; empty until all are played."""
    row = [(middle(seen, g, 16384, "clumping"), g) for g in range(len(games()))]
    return [] if any(v is None for v, _ in row) else [g for _, g in sorted(row, reverse=True)]


def first(seen):
    every = games()
    print("game  moves  circle  " + "".join(f"{k:>16}" for k in READINGS) + "    clumping at 4,096   stopped")
    for g in ranked(seen) or range(len(every)):
        row = [middle(seen, g, 16384, k) for k in READINGS]
        if None in row:
            continue
        stopped = sum(seen[address(g, 16384, s)]["ending"] == "still" for s in SEEDS)
        print(f"{g:>4}  {len(every[g]):>5}  {'yes' if circle(every[g]) else 'no':<6}  " + "".join(f"{v:>16,.4f}" for v in row) + f"{middle(seen, g, 4096, 'clumping'):>18.2f}{stopped:>10}/3")
    for tokens in SIZES:
        print(f"\n{tokens:,} tokens, the middle game           with a circle   without   pairs with more by a circle")
        for k in READINGS:
            a, b = ([v for g in range(len(every)) if circle(every[g]) == want and (v := middle(seen, g, tokens, k)) is not None] for want in (True, False))
            if a and b:
                print(f"  {k:<34}{statistics.median(a):>14,.4f}{statistics.median(b):>12,.4f}   {sum((p > q) + (p == q) / 2 for p in a for q in b) / len(a) / len(b):.2f}   ({len(a)} and {len(b)} games)")
    # Stars and worlds in which nobody can lose stand apart at a glance. Do the others differ by more than their seeds?
    some = [g for g in range(len(every)) if any(map(any, every[g])) and middle(seen, g, 16384, "top_hub") < 0.25]
    for tokens in SIZES:
        rows = [[math.log2(1 + seen[address(g, tokens, s)]["clumping"]) for s in SEEDS] for g in some]
        between = statistics.variance(statistics.mean(r) for r in rows)
        seeds = statistics.mean(statistics.variance(r) for r in rows) / len(SEEDS)
        print(f"\n{tokens:,} tokens, the {len(some)} other games: their means spread by {between ** 0.5:.2f}, seeds alone would give {seeds ** 0.5:.2f} (log2 of 1 + clumping)")


def again(seen):
    rank = ranked(seen)
    for name, some in (("best", rank[:3]), ("worst", rank[-3:])):
        for g in some:
            for start in STARTS:
                m = [middle(seen, g, t, "clumping", NEW_SEEDS, start) for t in LARGER]
                if None not in m:
                    print(f"{name:<6} game {g:>2} {start or '-ring':<5}" + "".join(f"{v:8.1f}" for v in m) + ("   grows" if m[0] < m[1] < m[2] >= 2 else ""))


if __name__ == "__main__":
    (again if sys.argv[1:] == ["again"] else first)(readings(atlas.connect()))
