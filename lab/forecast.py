"""Branch E: says from the digits of a law alone, without playing, whether its network makes loops and grows.

    python3.12 lab/forecast.py learn     E1: fits the forecast of loops on one half of the first screen, and tries it there
    python3.12 lab/forecast.py test      E1: the same forecast on the other half
"""
import sys, zlib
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


if __name__ == "__main__":
    {"learn": lambda db: loops(db, False), "test": lambda db: loops(db, True)}[sys.argv[1]](atlas.connect())
