"""Branch E, experiment E4: says from the digits of a law how much its network will clump, as a number.

    python3.12 lab/amount.py learn     how well the numbers worked out from the rules do on laws already played, each left out once
    python3.12 lab/amount.py draw      draws eighty laws nobody has played, and says a number for each
    python3.12 lab/amount.py said      the forecasts as they were frozen before the first run
    python3.12 lab/amount.py luck      how often luck, and how often a forecast as good as it looks now, would pass the test
    python3.12 lab/amount.py read      the test

It is only about the corner of the laws that was played most: a child when there is enough for two (B 0), linked to all
neighbours of its parent it has room for (H 3), only the largest piece lives on (X 2). Something is contested, no links are bought.
"""
import itertools, math, sys, zlib
import numpy as np
import atlas, forecast, growth
from number import bare, beside, change, digit, nine, read as read_number

SIZE, LARGE = 16384, 65536
SEEDS, LARGE_SEEDS = (1, 2), (1, 2, 3)
HUB = 0.25  # an agent linked to more than this share of all makes the world a star
ORDER, EXPLAINED = 0.65, 0.25  # the forecast works from here on


def corner(law):
    return nine(law)[4:7] == "032" and digit(law, "C") != "0" and digit(law, "L") < "4"


def one_name(law):
    """A locked token is only kept out of stakes. Without stakes K 1 is K 0: the same worlds, agent by agent."""
    return change(law, K=0) if digit(law, "C") in "01" and digit(law, "K") == "1" else law


def of_world(run):
    """How much a world clumps: 0 dead, 1 like its random twin, and 1 more for each doubling of (1 + clumping over the twin)."""
    from export import ratio
    if run["ending"] == "dead":
        return 0.0
    r = run["readings"]
    over = ratio(r) or 0
    loops = r["links"] - r["agents"] + 1
    # A star or a tree is not order at many scales. It counts as its twin at most.
    if r.get("top_hub", 0) > HUB or loops < forecast.ENOUGH * r["agents"]:
        over = min(over, 1)
    return math.log2(1 + over)


def worlds(db, laws, tokens, seeds=None):
    """The amounts of all worlds of these laws after 4,096 steps, by law, start and seed."""
    laws, out = {one_name(law) for law in laws}, {}
    for branch in "AE":
        for run in atlas.finished(db, branch):
            law, a = one_name(bare(run["law"])), run["address"]
            if law in laws and run["steps"] == 4096 and run["tokens"] == tokens and not beside(a, "Mu", "Xt", "Mr"):
                if seeds is None or run["seed"] in seeds:
                    out.setdefault(law, {}).setdefault("-Rf32" if read_number(a).get("Rf") == "32" else "", {})[run["seed"]] = of_world(run)
    return out


def of_law(starts):
    """The mean over the seeds, then over the two starts."""
    return float(np.mean([np.mean(list(seeds.values())) for seeds in starts.values()]))


# Laws of the corner played before 22 December 2026, evening. Nothing played later is learned from.
OLD = tuple(sorted({one_name(law) for law in forecast.WINNER + forecast.ELSE + forecast.MISSES + forecast.STAY + forecast.MOVE + growth.LOOPS if corner(law)}))


def numbers(law):
    """Three numbers worked out from the rules, each with its reason."""
    c, d, f, p, b, h, x, l, k = map(int, nine(law))
    # A link can go although both its ends live and have room: it steps on, it is cut when idle, or it costs nothing and only use holds it.
    kept = 0.5 ** ((l & 1) + (l >> 1 & 1) + (k == 2))
    # Tokens that pass to the poorest neighbour keep it alive, and with it its links. They pass along links, so these must stay.
    evened = kept * (p & 1)
    # Where places are contested the loser is taken over and lives. Elsewhere a way of playing spreads by births and deaths only.
    taken = float(c == 3)
    return [kept, evened, taken]


# Fitted on OLD by least squares and rounded: 0.66, 0.92, 1.32, 0.47.
WEIGHTS = (0.7, 0.9, 1.3, 0.5)


def formula(law):
    return WEIGHTS[0] + sum(w * v for w, v in zip(WEIGHTS[1:], numbers(law)))


def fit(rows, amounts, pull):
    """A weighted sum with weights pulled towards 0."""
    x, y = np.array(rows, float), np.array(amounts, float)
    mid, wide = x.mean(0), x.std(0)
    wide[wide == 0] = 1
    a = (x - mid) / wide
    w = np.linalg.solve(a.T @ a + pull * np.eye(a.shape[1]), a.T @ (y - y.mean()))
    return lambda rows: (np.array(rows, float) - mid) / wide @ w + y.mean()


# The pull of the bare digits is the best of 3, 10, 20, 40 and 80 on the old laws: the rival is as strong as we can make it.
FORMS = {"worked-out numbers": (numbers, 1e-9), "bare digits": (forecast.digits, 20)}


def order(said, amounts):
    """How often two laws come out the right way round: 1 is perfect, 0.5 is chance."""
    s, y = np.array(said), np.array(amounts)
    i, j = np.triu_indices(len(y), 1)
    a, b = np.sign((s[i] - s[j]).round(9)), np.sign(y[i] - y[j])
    return float(np.mean((1 + a * b)[b != 0] / 2))


def explained(said, amounts):
    """The share of the spread between laws that the forecast accounts for. Saying their own mean for all gives 0, worse is below 0."""
    s, y = np.array(said), np.array(amounts)
    return float(1 - ((y - s) ** 2).sum() / ((y - y.mean()) ** 2).sum())


def noise(cells):
    """How far a law's number would move with other seeds, squared; and the most any forecast could explain."""
    moves = np.mean([sum(np.var(list(s.values()), ddof=1) / len(s) for s in starts.values()) / len(starts) ** 2 for starts in cells.values()])
    return moves, 1 - moves / np.var([of_law(starts) for starts in cells.values()], ddof=1)


def left_out(form, pull, laws, amounts):
    return [fit([form(o) for o in laws if o != law], [amounts[o] for o in laws if o != law], pull)([form(law)])[0] for law in laws]


def table(rows, amounts):
    print(f"  {'forecast':<38}order   explained")
    for name, said in rows:
        print(f"  {name:<38}{order(said, amounts):5.2f}   {explained(said, amounts):6.2f}")


def learn(db):
    cells = worlds(db, OLD, SIZE)
    y = {law: of_law(cells[law]) for law in OLD}
    row = [y[law] for law in OLD]
    moves, most = noise(cells)
    print(f"{len(OLD)} old laws at {SIZE:,} tokens, each left out once. Their numbers: mean {np.mean(row):.2f}, spread {np.std(row):.2f}")
    print(f"other seeds move a law's number by {math.sqrt(moves):.2f}; no forecast could explain more than {most:.2f}\n")
    table([("the same number for every law", [np.mean(row)] * len(row))] + [(name, left_out(form, pull, OLD, y)) for name, (form, pull) in FORMS.items()], row)
    second = [law for law in OLD if law in {one_name(l) for l in forecast.STAY + forecast.MOVE}]
    first = [law for law in OLD if law not in second]
    for a, b, what in ((first, second, "fitted before E3, tried on E3"), (second, first, "fitted on E3, tried on the others")):
        print(f"\n{what}: {len(a)} laws to learn from, {len(b)} to try")
        table([(name, fit([form(l) for l in a], [y[l] for l in a], pull)([form(l) for l in b])) for name, (form, pull) in FORMS.items()], [y[l] for l in b])
    x = np.c_[np.ones(len(OLD)), [numbers(law) for law in OLD]]
    print("\nfitted on all: " + " ".join(f"{w:.2f}" for w in np.linalg.lstsq(x, np.array(row), rcond=None)[0]) + f", used: {WEIGHTS}")
    print("\nways a link can go, tokens pass: laws, mean")
    for passes, ways in itertools.product((1, 0), range(4)):
        some = [y[law] for law in OLD if int(digit(law, "P")) & 1 == passes and numbers(law)[0] == 0.5 ** ways]
        print(f"  {ways}  {'yes' if passes else 'no '}   {len(some):>2}   {np.mean(some):.2f}" if some else f"  {ways}  {'yes' if passes else 'no '}    0")
    # Outside the corner there are only short worlds from the ring with one seed. They serve as a warning, not as a test.
    short = {law: of_world(r[SIZE, 1]) for law, r in growth.by_law(db, "A").items() if bare(law) == law and (SIZE, 1) in r}
    some = [law for law in short if digit(law, "H") in "23" and digit(law, "C") != "0" and not corner(law)]
    print(f"\noutside the corner, {len(some)} laws of the first screen that can add loops at birth: order {order([formula(law) for law in some], [short[law] for law in some]):.2f}")


def draw(db):
    from design import laws, spread
    played = {one_name(bare(row[0])) for row in db.execute("select distinct law from runs")}
    pool = [law for law in laws() if corner(law) and one_name(law) == law and law not in played]
    chosen = sorted(spread(pool, 80, 7))
    cells = worlds(db, OLD, SIZE)
    form, pull = FORMS["bare digits"]
    rival = fit([form(law) for law in OLD], [of_law(cells[law]) for law in OLD], pull)([form(law) for law in chosen])
    print(f"# {len(pool)} laws to draw from")
    lines = [f"{law} {formula(law):.2f} {r:.2f}" for law, r in zip(chosen, rival)]
    for k in range(0, len(lines), 5):
        print("    " + "   ".join(lines[k:k + 5]))


# Drawn and frozen before any of them was played: the law, what the worked-out numbers say, what the bare digits say.
FROZEN = """
    C1F1P0-B0H3-X2-L0K0 1.60 1.74   C1F1P0-B0H3-X2-L3K2 0.81 0.52   C1F1P1-B0H3-X2-L3K2 0.97 1.40   C1F1P2-B0H3-X2-L1K0 1.15 1.28   C1F1P2-B0H3-X2-L2K0 1.15 0.91
    C1F1P2-B0H3-X2-L2K2 0.92 0.37   C1F1P3-B0H3-X2-L3K2 0.97 1.28   C1F2P0-B0H3-X2-L3K2 0.81 0.35   C1F2P1-B0H3-X2-L2K2 1.25 0.93   C1F2P2-B0H3-X2-L1K0 1.15 1.11
    C1F2P2-B0H3-X2-L2K2 0.92 0.20   C1F2P3-B0H3-X2-L0K0 2.90 2.33   C1F2P3-B0H3-X2-L1K0 1.80 1.73   C1F2P3-B0H3-X2-L3K2 0.97 1.11   C1F3P0-B0H3-X2-L2K2 0.92 -0.07
    C1F3P0-B0H3-X2-L3K0 0.92 0.77   C1F3P1-B0H3-X2-L0K0 2.90 2.32   C1F3P1-B0H3-X2-L1K0 1.80 1.72   C1F3P1-B0H3-X2-L2K0 1.80 1.34   C1F3P2-B0H3-X2-L0K0 1.60 1.59
    C2D0F0P0-B0H3-X2-L0K1 1.60 1.74   C2D0F0P0-B0H3-X2-L2K2 0.92 0.36   C2D0F0P2-B0H3-X2-L1K1 1.15 1.28   C2D0F0P3-B0H3-X2-L1K1 1.80 1.89   C2D0F0P3-B0H3-X2-L2K0 1.80 1.65
    C2D0F0P3-B0H3-X2-L3K1 1.25 1.82   C2D0F2P2-B0H3-X2-L3K2 0.81 0.70   C2D0F3P1-B0H3-X2-L0K1 2.90 2.38   C2D0F3P3-B0H3-X2-L1K1 1.80 1.66   C2D1F0P0-B0H3-X2-L2K2 0.92 0.55
    C2D1F0P1-B0H3-X2-L0K1 2.90 2.80   C2D1F0P1-B0H3-X2-L2K0 1.80 1.96   C2D1F0P2-B0H3-X2-L0K1 1.60 2.07   C2D1F0P3-B0H3-X2-L3K2 0.97 1.60   C2D1F1P0-B0H3-X2-L3K1 0.92 1.32
    C2D1F1P2-B0H3-X2-L1K1 1.15 1.54   C2D1F1P2-B0H3-X2-L3K2 0.81 1.05   C2D1F1P3-B0H3-X2-L0K0 2.90 2.88   C2D1F1P3-B0H3-X2-L0K1 2.90 2.75   C2D1F1P3-B0H3-X2-L2K2 1.25 1.37
    C2D1F2P0-B0H3-X2-L0K0 1.60 1.96   C2D1F2P0-B0H3-X2-L3K2 0.81 0.74   C2D1F2P1-B0H3-X2-L1K1 1.80 2.10   C2D1F2P1-B0H3-X2-L3K0 1.25 2.15   C2D1F2P2-B0H3-X2-L1K1 1.15 1.37
    C2D1F3P0-B0H3-X2-L1K1 1.15 1.10   C2D1F3P1-B0H3-X2-L2K2 1.25 1.19   C2D1F3P1-B0H3-X2-L3K0 1.25 2.03   C2D1F3P3-B0H3-X2-L1K0 1.80 1.99   C3D0F1P1-B0H3-X2-L0K1 3.40 2.99
    C3D0F2P3-B0H3-X2-L2K1 2.30 1.73   C3D1F0P2-B0H3-X2-L2K2 1.42 1.00   C3D1F1P2-B0H3-X2-L0K0 2.10 2.58   C3D1F1P3-B0H3-X2-L2K2 1.75 1.68   C3D1F2P0-B0H3-X2-L1K0 1.65 1.67
    C3D1F2P2-B0H3-X2-L3K1 1.42 1.60   C3D1F3P0-B0H3-X2-L0K1 2.10 2.01   C3D1F3P3-B0H3-X2-L0K1 3.40 2.77   C3D2F0P0-B0H3-X2-L3K1 1.42 1.55   C3D2F0P1-B0H3-X2-L2K1 2.30 2.13
    C3D2F0P1-B0H3-X2-L3K2 1.48 2.02   C3D2F0P2-B0H3-X2-L1K0 1.65 1.91   C3D2F0P2-B0H3-X2-L1K1 1.65 1.77   C3D2F0P3-B0H3-X2-L0K0 3.40 3.12   C3D2F0P3-B0H3-X2-L1K0 2.30 2.52
    C3D2F1P0-B0H3-X2-L1K0 1.65 1.83   C3D2F1P0-B0H3-X2-L2K0 1.65 1.46   C3D2F1P1-B0H3-X2-L1K0 2.30 2.70   C3D2F1P1-B0H3-X2-L1K1 2.30 2.57   C3D2F2P0-B0H3-X2-L2K2 1.42 0.75
    C3D2F2P1-B0H3-X2-L3K1 1.75 2.33   C3D2F2P2-B0H3-X2-L0K0 2.10 2.41   C3D2F2P3-B0H3-X2-L0K0 3.40 3.02   C3D2F2P3-B0H3-X2-L2K1 2.30 1.91   C3D2F3P0-B0H3-X2-L3K1 1.42 1.33
    C3D2F3P1-B0H3-X2-L3K2 1.48 1.79   C3D2F3P2-B0H3-X2-L0K1 2.10 2.15   C3D2F3P2-B0H3-X2-L2K2 1.42 0.77   C3D2F3P2-B0H3-X2-L3K2 1.31 1.06   C3D2F3P3-B0H3-X2-L2K2 1.75 1.38
"""
SAID = {law: (float(a), float(b)) for law, a, b in zip(*[iter(FROZEN.split())] * 3)}
# What the same number for every law would be: the mean of the old laws.
SAME = 1.95
# The eight with the highest and the eight with the lowest forecast are played larger too. Ties are broken by a sum over the digits.
RANKED = sorted(SAID, key=lambda law: (-SAID[law][0], zlib.crc32(nine(law).encode())))
HIGH, LOW = RANKED[:8], RANKED[-8:]


def addresses():
    for tokens, laws, seeds in ((SIZE, SAID, SEEDS), (LARGE, HIGH + LOW, LARGE_SEEDS)):
        for seed in seeds:
            for law in laws:
                for start in forecast.STARTS:
                    yield tokens, forecast.address(law, tokens, seed, start)


def said():
    over = lambda v: 2 ** v - 1
    print("law         worked out   clumping over the twin   bare digits")
    for law in RANKED:
        a, b = SAID[law]
        print(f"{law}      {a:5.2f}                {over(a):5.1f}         {b:5.2f}" + ("   also larger" if law in HIGH + LOW else ""))
    print(f"\n{len(SAID)} laws, {sum(1 for _ in addresses())} worlds")


def works(a, y):
    return order(a, y) >= ORDER and explained(a, y) >= EXPLAINED


def better(a, b, y, rng, times=2000):
    """How often the first forecast has the smaller error when laws are drawn again from those played."""
    gain = (np.array(b) - y) ** 2 - (np.array(a) - y) ** 2
    return float(np.mean(gain[rng.integers(0, len(y), (times, len(y)))].mean(1) > 0))


def by_split(high, low):
    """How often a chance split of the sixteen laws would give the first eight so much more, or more."""
    both = np.array(high + low)
    top = np.array([both[list(k)].sum() for k in itertools.combinations(range(16), 8)])
    return float(np.mean(top >= sum(high) - 1e-9))


def luck(db, times=4000):
    rng = np.random.default_rng(4)
    a, b = (np.array([SAID[law][k] for law in SAID]) for k in (0, 1))
    cells = worlds(db, OLD, SIZE)
    y = {law: of_law(cells[law]) for law in OLD}
    form, pull = FORMS["worked-out numbers"]
    misses = np.array([y[law] for law in OLD]) - np.array(left_out(form, pull, OLD, y))
    old = np.array(list(y.values()))
    blind = [works(a, rng.choice(old, len(a))) for _ in range(times)]
    print(f"passes by luck, amounts of old laws dealt out by chance: {np.mean(blind):.4f}")
    order_only = [order(a, rng.choice(old, len(a))) >= ORDER for _ in range(times)]
    print(f"  the order alone: {np.mean(order_only):.4f}")
    for wide in (1, 1.25, 1.5):
        got = [a + wide * rng.choice(misses, len(a)) for _ in range(times)]
        print(f"misses {wide} times those on left-out old laws: passes {np.mean([works(a, g) for g in got]):.2f}, "
              f"middle order {np.median([order(a, g) for g in got]):.2f}, explained {np.median([explained(a, g) for g in got]):.2f}, "
              f"surely better than the bare digits {np.mean([better(a, b, g, rng, 400) >= 0.95 for g in got[:1000]]):.2f}")


def read(db):
    cells = worlds(db, SAID, SIZE, SEEDS)
    done = [law for law in SAID if len(cells.get(law, {})) == 2 and all(len(s) == len(SEEDS) for s in cells[law].values())]
    print(f"{len(done)} of {len(SAID)} laws finished at {SIZE:,} tokens")
    if len(done) < len(SAID):
        return
    y = np.array([of_law(cells[law]) for law in done])
    a, b = (np.array([SAID[law][k] for law in done]) for k in (0, 1))
    moves, most = noise(cells)
    print(f"mean {y.mean():.2f}, spread {y.std():.2f}. Other seeds move a law's number by {math.sqrt(moves):.2f}; no forecast could explain more than {most:.2f}\n")
    table([("the same number for every law", [SAME] * len(y)), ("worked-out numbers", a), ("bare digits", b)], y)
    print(f"\nthe forecast {'works' if works(a, y) else 'does not work'}: order at least {ORDER} and explained at least {EXPLAINED}")
    print(f"smaller error than the bare digits in {100 * better(a, b, y, np.random.default_rng(4)):.0f} of 100 redraws of the laws (95 are needed)")
    big = worlds(db, HIGH + LOW, LARGE, LARGE_SEEDS)
    whole = lambda law: len(big.get(law, {})) == 2 and all(len(s) == len(LARGE_SEEDS) for s in big[law].values())
    amount = dict(zip(done, y))
    print("\nlaw         said   16,384   from the ring   from 32 founders   65,536")
    for law in sorted(done, key=lambda l: -amount[l]):
        ring, small = (np.mean(list(cells[law][start].values())) for start in forecast.STARTS)
        print(f"{law}  {SAID[law][0]:5.2f}   {amount[law]:5.2f}       {ring:5.2f}             {small:5.2f}         " + (f"{of_law(big[law]):5.2f}" if whole(law) else ""))
    if all(map(whole, HIGH + LOW)):
        high, low = ([of_law(big[law]) - amount[law] for law in group] for group in (HIGH, LOW))
        print(f"\nfrom {SIZE:,} to {LARGE:,} tokens: the eight highest forecasts gain {np.mean(high):+.2f}, the eight lowest {np.mean(low):+.2f}; "
              f"a chance split gives this in {by_split(high, low):.4f} of cases")


if __name__ == "__main__":
    said() if sys.argv[1] == "said" else {"learn": learn, "draw": draw, "luck": luck, "read": read}[sys.argv[1]](atlas.connect())
