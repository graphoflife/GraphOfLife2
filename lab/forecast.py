"""Branch E: says from the digits of a law alone, without playing, whether its network makes loops and grows.

    python3.12 lab/forecast.py learn     E1: fits the forecast of loops on one half of the first screen, and tries it there
    python3.12 lab/forecast.py test      E1: the same forecast on the other half
    python3.12 lab/forecast.py draw      E2: draws laws nobody has played, 20 that should grow and 20 that should not
    python3.12 lab/forecast.py grow      E2: did they?
    python3.12 lab/forecast.py draw-stay E3: the three rules, 20 laws whose links stay where they are and 20 whose links move or are cut
    python3.12 lab/forecast.py stay      E3: which of them grow?
"""
import math, statistics, sys, zlib
import numpy as np
import atlas, growth

ENOUGH = 0.1  # loops per agent: from here on a law "makes loops"


def account(law):
    """Numbers worked out from the rules, for an agent with four links that has just enough to have a child."""
    c, d, f, p, b, h, x, l, k = map(int, law)
    # Tokens the child gets: enough for all its links, or by choice (one answer in three is "half"), or half of a win of four.
    share, given = ((1, 5), (1 / 3, 5), (1, 2))[b]
    room = given - 1
    # Every link of a child beyond the one to its parent closes a loop. A handed-over link closes none.
    child = share * (0, 0, min(1, room), min(4, room), min(4, room) / 2)[h]
    return {"loops a birth adds": child, "links are bought": float(l >= 4), "links vanish with the dead": float(x == 2),
            "links step on": float(l & 1), "unused links go": float(l >> 1 & 1), "tokens pass by themselves": float(p & 1),
            "nothing is contested": float(c == 0)}


def can_loop(law):
    """Links less agents never rises by any other rule: a move keeps the number of links, and a death or a cut never adds one more than it takes."""
    n = account(law)
    return n["loops a birth adds"] > 0 or n["links are bought"] > 0


def numbers(law):
    n = account(law)
    return [np.log2(1 + n["loops a birth adds"])] + [v for k, v in n.items() if k not in ("loops a birth adds", "links are bought")]


def digits(law):
    """The same without any thinking: one number for each option of each digit."""
    return [float(law[i] == str(o)) for i, n in enumerate((4, 3, 4, 4, 3, 4, 3, 4, 3)) for o in range(n)]


def fit(rows, hits, pull=1.0):
    """Chance of a hit as a smooth function of a weighted sum, weights pulled towards 0."""
    x, y = np.array(rows, float), np.array(hits, float)
    mid, wide = x.mean(0), x.std(0) + 1e-9
    a = np.c_[np.ones(len(x)), (x - mid) / wide]
    w, hold = np.zeros(a.shape[1]), pull * np.eye(a.shape[1])
    hold[0, 0] = 1e-6
    for _ in range(50):
        p = 1 / (1 + np.exp(-a @ w))
        w -= np.linalg.solve(a.T * (p * (1 - p)) @ a + hold, a.T @ (p - y) + hold @ w)
    return lambda rows: 1 / (1 + np.exp(-np.c_[np.ones(len(rows)), (np.array(rows, float) - mid) / wide] @ w)), w[1:]


def order(chance, hits):
    """How often a law with loops is ranked above one without: 1 is perfect, 0.5 is chance."""
    a, b = ([c for c, h in zip(chance, hits) if h == want] for want in (True, False))
    return sum((p > q) + (p == q) / 2 for p in a for q in b) / (len(a) * len(b))


def screened(db):
    """The laws of the first screen, and loops, loops per agent and agents of their worlds at 16,384 tokens."""
    out = {}
    for law, r in growth.by_law(db, "A").items():
        if len(law) == 9 and (4096, 1) in r and (16384, 1) in r:
            v = r[16384, 1]["readings"]
            loops = v["links"] - v["agents"] + 1
            out[law] = (loops, loops / max(v["agents"], 1), v["agents"])
    return out


def halves(laws):
    mine = [law for law in sorted(laws) if zlib.crc32(law.encode()) % 2 == 0]
    return mine, [law for law in sorted(laws) if law not in set(mine)]


FORMS = {"worked-out numbers": numbers, "digits alone": digits}


def table(name, laws, hits, chances):
    print(f"\n{name}: {len(laws)} laws, {sum(hits)} make loops")
    print(f"  {'forecast':<34}right   finds   of those named   order")
    for what, chance in chances.items():
        said = [c > 0.5 for c in chance]
        both = sum(s and h for s, h in zip(said, hits))
        print(f"  {what:<34}{sum(s == h for s, h in zip(said, hits)):>4}{both:>5} of {sum(hits):<3}{both:>6} of {sum(said):<3}      {order(chance, hits):.2f}")


def loops(db, last):
    seen = screened(db)
    learn, test = halves(seen)
    hit = lambda law: seen[law][1] > ENOUGH and seen[law][2] >= 500
    hits = [hit(law) for law in learn]
    fits = {what: fit([form(law) for law in learn], hits) for what, form in FORMS.items()}
    plain = lambda laws: {"no law makes loops": [0.0] * len(laws), "every law that can": [float(can_loop(law)) for law in laws]}
    if not last:
        # Each law is left out once and forecast from the others.
        left = {what: [fit([form(l) for l in learn if l != law], [h for l, h in zip(learn, hits) if l != law])[0]([form(law)])[0] for law in learn] for what, form in FORMS.items()}
        table("the half to learn from, each law left out once", learn, hits, {**plain(learn), **left})
        print("\nweights: " + ", ".join(f"{k} {w:+.2f}" for k, w in zip([k for k in account(learn[0]) if k != "links are bought"], fits["worked-out numbers"][1])))
        return
    hits = [hit(law) for law in test]
    chances = {what: fits[what][0]([form(law) for law in test]) for what, form in FORMS.items()}
    table("the other half", test, hits, {**plain(test), **chances})
    cannot = [law for law in test if not can_loop(law)]
    print(f"\n{len(cannot)} laws that cannot make loops: at most {max(seen[law][0] for law in cannot):.0f} loop in a world")
    print("\nwrong with the worked-out numbers: " + ", ".join(f"{law} ({c:.2f}, {seen[law][1]:.2f} loops per agent)" for law, c, h in zip(test, chances["worked-out numbers"], hits) if (c > 0.5) != h))


# E2. Every place and its neighbours are copied at birth, and what hangs loose is lost.
def named(law):
    return law[4] == "0" and law[5] == "3" and law[6] == "2"


def misses_one(law):
    """Can make loops, but one of the three digits is another."""
    return law[5] in "23" and (law[4] == "0") + (law[5] == "3") + (law[6] == "2") == 2


FIRST = (("WINNER", lambda l: named(l) and l[2] == "1", 10, 2), ("ELSE", lambda l: named(l) and l[2] != "1", 10, 3), ("MISSES", misses_one, 20, 4))
SECOND = (("STAY", lambda l: named(l) and l[3] != "0" and l[7] == "0", 20, 5), ("MOVE", lambda l: named(l) and l[3] != "0" and l[7] in "123", 20, 6))


def draw(db, groups):
    from design import laws, spread
    played = {row[0][:9] for row in db.execute("select distinct law from runs")}
    pool = [law for law in laws() if law[0] in "123" and law[7] < "4" and law not in played]
    for name, group, n, luck in groups:
        some = [law for law in pool if group(law)]
        print(f"# {len(some)} laws to draw from\n{name} = {tuple(sorted(spread(some, n, luck)))}")


# Drawn on 22 December 2026, before any of them was played.
WINNER = ("101003210", "101203201", "101303200", "211003200", "211103222", "211303231", "301003232", "311203222", "321103220", "321203211")
ELSE = ("102103210", "103003232", "103203211", "212003221", "212303222", "213203200", "303303201", "310303211", "320103220", "320203232")
MISSES = ("101003332", "102202222", "102203110", "103313221", "200103101", "200302222", "203023210", "211013201", "211223220", "212303032",
    "213102231", "300002210", "311103322", "313203001", "313303310", "320003122", "320323200", "321302211", "322113232", "322123230")
# Drawn on the same day, after E2 was read and before any of these was played.
STAY = ("101103200", "101203200", "102103200", "102203201", "103303201", "203203201", "210203200", "211103201", "212203200", "212303201",
    "213103201", "213303200", "300303200", "311303201", "320103201", "320203200", "320303201", "321303201", "322103200", "323203200")
MOVE = ("101103210", "101303231", "102103220", "102203221", "103203232", "103303220", "200103231", "200203230", "203203222", "211103211",
    "211203210", "212303232", "310303220", "311103222", "313103231", "320303211", "321203232", "322103210", "322303222", "323303211")

SIZES, STARTS = (4096, 16384, 65536), ("", "-f32")


def address(law, tokens, seed, start):
    # Listening is remembering where a law has no signals.
    return f"{law}-g{8 if law[0] == '1' else 0}-m{3 if law[3] in '23' else 2}-u4-t{tokens}-s{seed}{start}"


def cells(db, branch="E"):
    """Clumping over the twin by law, start, tokens and seed, after 4,096 steps. A world that died counts as 0."""
    from export import ratio
    out = {}
    for r in atlas.finished(db, branch):
        # The same laws at other rates (I2) and played longer (I4) are read by lab/flow.py.
        if "-u4-" not in r["address"] or "-w" in r["address"] or r["steps"] != 4096:
            continue
        start = "-f32" if "-f32" in r["address"] else ""
        out[r["law"][:9], start, r["tokens"], r["seed"]] = (0 if r["ending"] == "dead" else ratio(r["readings"]) or 0, r["readings"])
    return out


def medians(seen, law, start, seeds):
    """One median for every size that is complete, from the smallest on."""
    out = []
    for t in SIZES:
        row = [seen.get((law, start, t, s)) for s in seeds]
        if None in row:
            break
        out.append(statistics.median(v for v, _ in row))
    return out


def rises(m):
    return all(a < b for a, b in zip(m, m[1:])) and (len(m) < 3 or m[2] >= 2)


def by_luck(a, n, b, m):
    """How often chance alone would give the first group so many of all the hits, or more."""
    return sum(math.comb(n, k) * math.comb(m, a + b - k) for k in range(a, min(n, a + b) + 1)) / math.comb(n + m, a + b)


def grow(db, groups, ahead):
    """The first `ahead` groups are the ones named to grow."""
    seen, won = cells(db), {}
    for title, group in groups:
        print(f"\n{title}\nlaw         from the ring              from 32 founders           links/agent   agents   largest hub")
        for law in group:
            seeds = range(1, 7) if all((law, start, t, s) in seen for start in STARTS for t in SIZES for s in range(4, 7)) else range(1, 4)
            both = [medians(seen, law, start, seeds) for start in STARTS]
            last = [v[1] for start in STARTS for s in seeds if (v := seen.get((law, start, SIZES[max(len(both[0]), 1) - 1], s)))]
            grows = all(len(m) == 3 and rises(m) for m in both)
            won[law] = grows
            mid = lambda key: statistics.median(r.get(key, 0) for r in last) if last else 0
            print(f"{law}  " + "  ".join(f"{' '.join(f'{v:7.1f}' for v in m):<25}" for m in both) + f"  {mid('links_per_agent'):6.2f}  {mid('agents'):9,.0f}   {mid('top_hub'):8.3f}   " + ("grows" if grows else "not finished" if any(len(m) < 2 for m in both) else "") + ("  (six seeds)" if len(seeds) == 6 else ""))
    count = [sum(won[law] for law in group) for _, group in groups]
    print("\ngrow from both starts: " + ", ".join(f"{n} of {len(group)} {title}" for n, (title, group) in zip(count, groups)))
    print(f"so many named laws or more by luck alone: {by_luck(sum(count[:ahead]), 20, sum(count[ahead:]), 20):.4f}")


if __name__ == "__main__":
    {"draw": lambda db: draw(db, FIRST), "draw-stay": lambda db: draw(db, SECOND),
     "grow": lambda db: grow(db, (("named, tokens to the winner", WINNER), ("named, tokens elsewhere", ELSE), ("one digit missing", MISSES)), 2),
     "stay": lambda db: grow(db, (("named, links stay", STAY), ("links move or are cut", MOVE)), 1),
     "learn": lambda db: loops(db, False), "test": lambda db: loops(db, True)}[sys.argv[1]](atlas.connect())
