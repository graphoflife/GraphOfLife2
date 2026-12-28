"""Branches P, Q and R: the rules of the two older projects that were missing here, minds that grow, and springs with veins.

    python3.12 lab/design.py missing    asks for the worlds of P1, P2, Q1 and R1
    python3.12 lab/missing.py rules     P1: what does each of the missing rules do to a world?
    python3.12 lab/missing.py second    P2: the second set of rules of the first Graph of Life, whole and with one rule taken out
    python3.12 lab/missing.py grow      Q1: do minds made of rules grow, and do they read looks?
    python3.12 lab/missing.py springs   R1: what do springs and veins do where food runs downhill?
    python3.12 lab/missing.py heads     P3: does a coalition counted by heads stop the rich?
    python3.12 lab/missing.py any       P4: what does a head count do to laws drawn by chance?
    python3.12 lab/missing.py wake      R2: do springs and veins wake up worlds that stand still?
    python3.12 lab/missing.py last      R3: do they stay awake, and does a larger land hold more kinds of lives?
    python3.12 lab/missing.py draw      prints the laws of R2 and P4. Done once
"""
import statistics, sys
import atlas, beauty, taste
from minds import differ
from number import digit, name as numbered, nine

START = "-Rf32"
median = statistics.median


def address(law, tokens, seed, mind=None, rate="Mu4", more="", start=START):
    return numbered(f"{law}-{mind or 'M3'}-{rate}-T{tokens}-S{seed}{start}{more}")


# P1. Three laws liked in the first round of the tournament, one for each kind of contest that has one, and three others that live long.
LAWS = ("C3D0F0P1-B2H3-X1-L1K0", "C1F1P1-B0H3-X0-L0K1", "C4F2P0-B1H3-X0-L1K0", "C2D1F2P3-B0H3-X3-L0K0", "C3D2F3P2-B2H2-X3-L3K2", "C4F3P0-B0H4-X3-L0K0")
RULES = {"-Xa7": "old age", "-Bm1": "two parents", "-Bm2": "two parents, the richest", "-Cc3": "infection", "-Ml8": "living minds change"}
SEEDS, TOKENS, STEPS = range(1, 7), 4096, 4096


def meant(law, rule):
    return rule != "-Cc3" or digit(law, "C") in "12"


def rules_wanted():
    for law in LAWS:
        for rule in ("", *RULES):
            if meant(law, rule):
                for seed in SEEDS:
                    yield TOKENS, address(law, TOKENS, seed, more=rule), STEPS


READ = {"agents": "agents", "kinds of lives": "life_kinds", "births": "births", "bits of mind": "strategy_bits", "Gini": "gini", "links/agent": "links_per_agent", "in loops": "in_core", "largest hub": "top_hub"}


def stored(branch):
    """By address and steps. A few of these worlds had been played for another branch already, and nothing is played twice."""
    asked, out = {(a, steps) for b, _, a, steps in wanted() if b == branch}, {}
    for r in atlas.connect().execute("select address, steps, ending, readings from runs where state='done'"):
        if (r["address"], r["steps"]) in asked:
            readings = atlas.json.loads(r["readings"])
            out[r["address"], r["steps"]] = {} if r["ending"] == "dead" or readings.get("agents", 0) < 8 else readings
    return out


def table(title, cells, read=READ):
    """One line for each cell {name: six readings}. A star: differs from the first line, as `differ` says."""
    first = next(iter(cells.values()))
    print(f"\n{title}\n{'':<26}" + "".join(f"{name:>15}" for name in read) + "   alive  busy  of the liked kind")
    marks = {}
    for name, rows in cells.items():
        if None in rows:
            print(f"{name:<26} not finished")
            continue
        out = ""
        for what, key in read.items():
            a, b = ([(r or {}).get(key) or 0 for r in x] for x in (first, rows))
            star = rows is not first and None not in first and differ(a, b)
            if star:
                marks[name, what] = median(b) > median(a)
            out += f"{median(b):>14.3f}{'*' if star else ' '}"
        lives = [r for r in rows if r]
        print(f"{name:<26}{out}   {len(lives)} of {len(rows)}   {sum(beauty.busy(r, STEPS) for r in lives)}     {sum(taste.kind(r) == 'a few loops' for r in lives)}")
    return marks


def read_rules():
    seen, marks = stored("P"), {}
    for law in LAWS:
        cells = {RULES.get(rule, "as it is"): [seen.get((address(law, TOKENS, s, more=rule), STEPS)) for s in SEEDS] for rule in ("", *RULES) if meant(law, rule)}
        marks[law] = table(law, cells)
    print("\nin how many laws a rule changes a reading: higher, lower")
    for rule, name in RULES.items():
        laws = [law for law in LAWS if meant(law, rule)]
        print(f"{name:<26}" + "".join(f"{what} {sum(marks[law].get((name, what)) is True for law in laws)}, {sum(marks[law].get((name, what)) is False for law in laws)};  " for what in READ) + f"of {len(laws)}")


# P2. B2 of the first Graph of Life: places by stakes, coalitions, neighbours join hands, two links at birth, only links that are not needed lapse,
# old age, a smallest child, and home counts more. One founder for every hundred tokens and 1,000 steps, as then.
B2, WHOLE, NET = "C3D2F1P2-B1H2-X0-L2K0", ("-Xa7", "-Bc10", "-Ci1.5k0.3"), "M4"
CASES = {"whole": WHOLE, "without old age": WHOLE[1:], "without a smallest child": (WHOLE[0], WHOLE[2]), "without home": WHOLE[:2], "none of the three": ()}
TOKENS2, STEPS2, SEEDS2 = 16384, 1024, range(1, 11)


def second_wanted():
    for rules in CASES.values():
        for seed in SEEDS2:
            yield TOKENS2, address(B2, TOKENS2, seed, NET, "Mu2", "".join(rules), "-Rf164"), STEPS2


def read_second():
    seen = stored("P")
    read = {"agents": "agents", "with one token": "poor", "Gini": "gini", "links/agent": "links_per_agent", "in loops": "in_core", "most cut off": "agent_cut", "dimension": "dimension", "births": "births"}
    table(f"{B2}, {TOKENS2:,} tokens, {STEPS2:,} steps, ten worlds each", {name: [seen.get((address(B2, TOKENS2, s, NET, "Mu2", "".join(rules), "-Rf164"), STEPS2)) for s in SEEDS2] for name, rules in CASES.items()}, read)


# Q1. Laws with a contest, and old age, because worlds in which nobody dies had no births after a while in a first look.
GROW = ("C1F1P1-B0H3-X0-L0K1", "C2D1F2P3-B0H3-X3-L0K0", "C3D0F0P1-B2H3-X1-L1K0", "C3D2F3P2-B2H2-X3-L3K2")
MINDS = {"remembers": ("M2", ""), "rules, no looks": ("M7", "-Xt12"), "rules and looks": ("M7", "")}
STEPS3 = 16384


def grow_address(law, seed, kind):
    mind, trial = MINDS[kind]
    return address(law, TOKENS, seed, mind, "Mu3", "-Xa7", trial + START)


def grow_wanted():
    for law in GROW:
        for kind in MINDS:
            for seed in SEEDS:
                yield TOKENS, grow_address(law, seed, kind), STEPS3


def read_grow():
    db, seen = atlas.connect(), stored("Q")
    for law in GROW:
        table(law, {kind: [seen.get((grow_address(law, s, kind), STEPS3)) for s in SEEDS] for kind in MINDS})
        print("   rules in a mind, rules in use, share decided by looks, bits of a pattern; at a quarter, half and the end")
        for kind in list(MINDS)[1:]:
            of = {}
            for s in SEEDS:
                run = db.execute("select id from runs where address=? and steps=? and state='done'", (grow_address(law, s, kind), STEPS3)).fetchone()
                for look in db.execute("select step, readings from looks where run=?", (run["id"],)) if run else ():
                    r = atlas.json.loads(look["readings"])
                    if r.get("agents", 0) >= 8:
                        of.setdefault(look["step"], []).append(r)
            at = [min(of, key=lambda k: abs(k - STEPS3 * part)) for part in (0.25, 0.5, 1)] if of else []
            print(f"   {kind:<18}" + "   ".join(f"{step:>6}: " + " ".join(f"{median(r.get(k) or 0 for r in of[step]):5.2f}" for k in ("rules_held", "rules_used", "rules_looks", "rules_bits")) for step in at))


# R1. Four laws in which food runs downhill and links that nothing passes are cut, so that a river can dig its bed. All of them drop what
# wears off at its own place, since springs take the place of that digit.
FLOWS = ("C4F2P0-B0H3-X0-L2K0", "C4F2P0-B1H3-X0-L3K0", "C4F2P2-B0H4-X3-L2K0", "C4F2P0-B0H2-X3-L4K0")
WATER = {"as it is": "", "veins": "-Cv1", "8 springs": "-Ce8", "8 springs and veins": "-Ce8-Cv1", "1 spring and veins": "-Ce1-Cv1", "64 springs and veins": "-Ce64-Cv1"}
TOKENS4 = 16384


def springs_wanted():
    for law in FLOWS:
        for more in WATER.values():
            for seed in SEEDS:
                yield TOKENS4, address(law, TOKENS4, seed, more=more), STEPS


def read_springs():
    seen, marks = stored("R"), {}
    read = {**READ, "on the ground": "on_ground", "near a spring": "spring_pull", "widest tenth": "vein_top", "widest": "vein_widest", "dimension": "dimension"}
    for law in FLOWS:
        marks[law] = table(law, {name: [seen.get((address(law, TOKENS4, s, more=more), STEPS)) for s in SEEDS] for name, more in WATER.items()}, read)


# P3. The six laws with coalitions in the atlas where one agent held most in a world of 4,096 tokens after at least 2,048 steps.
RICH = ("C3D2F1P0-B1H2-X1-L1K0", "C3D2F1P3-B1H2-X0-L6K2", "C3D2F3P1-B0H2-X0-L0K0", "C3D2F1P1-B1H1-X1-L2K2", "C3D2F1P3-B1H2-X0-L2K2", "C3D2F3P2-B2H2-X3-L3K2")
HEADS = {"tokens count": "", "heads count": "-Dw1"}


def heads_wanted():
    for law in RICH:
        for more in HEADS.values():
            for seed in SEEDS:
                yield TOKENS, address(law, TOKENS, seed, more=more), STEPS


def read_heads():
    seen = stored("P")
    read = {"agents": "agents", "the richest": "richest", "Gini": "gini", "links/agent": "links_per_agent", "largest hub": "top_hub", "births": "births", "kinds of lives": "life_kinds"}
    for law in RICH:
        table(law, {name: [seen.get((address(law, TOKENS, s, more=more), STEPS)) for s in SEEDS] for name, more in HEADS.items()}, read)


# R2. Drawn on 24 December 2026 from all laws of the flow world with rules that agents can follow (X is not 2) that drop what wears off
# at its own place, without the four of R1.
DRAWN = ("C4F2P0-B0H1-X0-L3K0", "C4F2P0-B0H2-X0-L5K0", "C4F2P0-B1H1-X1-L3K0", "C4F2P0-B1H1-X3-L0K0", "C4F2P0-B1H2-X3-L4K0", "C4F2P0-B1H3-X0-L1K0", "C4F2P1-B0H0-X1-L3K0", "C4F2P1-B0H2-X1-L7K0", "C4F2P1-B0H3-X0-L1K0", "C4F2P1-B1H0-X1-L0K0", "C4F2P1-B1H1-X3-L4K0", "C4F2P1-B1H4-X3-L2K0",
    "C4F2P2-B0H0-X3-L6K0", "C4F2P2-B0H3-X3-L7K0", "C4F2P2-B0H4-X0-L0K0", "C4F2P2-B1H1-X1-L5K0", "C4F2P2-B1H2-X1-L6K0", "C4F2P2-B1H4-X0-L2K0", "C4F2P3-B0H0-X1-L5K0", "C4F2P3-B0H2-X0-L6K0", "C4F2P3-B0H4-X1-L2K0", "C4F2P3-B0H4-X3-L4K0", "C4F2P3-B1H0-X3-L7K0", "C4F2P3-B1H3-X0-L5K0")
STEPS5, SEEDS5 = 2048, (1, 2, 3)
BOTH = {"as it is": "", "8 springs and veins": "-Ce8-Cv1"}


def draw():
    from design import laws, spread
    print(tuple(sorted(spread([law for law in laws() if digit(law, "C") == "4" and digit(law, "F") == "2" and digit(law, "X") != "2" and law not in FLOWS], 24, 24))))
    print(tuple(sorted(spread([law for law in laws() if nine(law)[:2] == "32" and digit(law, "X") != "2" and law not in RICH], 24, 25))))


def pairs_wanted(laws, both):
    for law in laws:
        for more in both.values():
            for seed in SEEDS5:
                yield TOKENS, address(law, TOKENS, seed, more=more), STEPS5


def read_pairs(branch, laws, both):
    seen, total = stored(branch), {}
    print("law         case                 alive  busy  liked kind   agents   births  kinds of lives  largest hub  the richest")
    for law in laws:
        for name, more in both.items():
            rows = [seen.get((address(law, TOKENS, s, more=more), STEPS5)) for s in SEEDS5]
            if None in rows:
                print(f"{law}   {name:<20} not finished")
                continue
            lives = [r for r in rows if r]
            mid = {k: median(r.get(k) or 0 for r in rows) for k in ("agents", "births", "life_kinds", "top_hub", "richest")}
            busy, liked = sum(beauty.busy(r, STEPS5) for r in lives), sum(taste.kind(r) == "a few loops" for r in lives)
            total[law, name] = (len(lives) >= 2, busy >= 2, liked >= 2, mid["births"], mid["life_kinds"], mid["richest"])
            print(f"{law}   {name:<20} {len(lives)}      {busy}     {liked}          {mid['agents']:7.0f}  {mid['births']:7.4f}  {mid['life_kinds']:7.1f}         {mid['top_hub']:.3f}      {mid['richest']:.3f}")
    done = [law for law in laws if all((law, name) in total for name in both)]
    print(f"\nlaws, of {len(done)}, by at least two of three worlds")
    for name in both:
        rows = [total[law, name] for law in done]
        print(f"{name:<20} alive {sum(r[0] for r in rows)}, busy {sum(r[1] for r in rows)}, busy and of the liked kind {sum(r[1] and r[2] for r in rows)}")
    old, new = ([total[law, name] for law in done] for name in both)
    still = [(a, b) for a, b in zip(old, new) if a[0] and a[3] < 0.002]
    print(f"nearly nobody born in the first case (fewer than 2 in a step for 1,000 agents): {len(still)} laws, busy in the second: {sum(b[1] for _, b in still)}")
    print(f"in the second case, more kinds of lives: {sum(b[4] > a[4] for a, b in zip(old, new))} laws; the richest holds less: {sum(b[5] < a[5] for a, b in zip(old, new))}, less than half: {sum(b[5] < a[5] / 2 for a, b in zip(old, new))}")
    print(f"becomes busy: {sum(b[1] and not a[1] for a, b in zip(old, new))}, stops being busy: {sum(a[1] and not b[1] for a, b in zip(old, new))}")


def wake_wanted():
    return pairs_wanted(DRAWN, BOTH)


# P4. Drawn on the same day from all laws with coalitions whose rules agents can follow, without the six of P3.
ANY = ("C3D2F0P0-B1H2-X1-L7K2", "C3D2F0P1-B2H2-X0-L5K0", "C3D2F0P2-B0H3-X1-L4K0", "C3D2F0P2-B1H1-X0-L3K1", "C3D2F0P3-B1H4-X3-L0K1", "C3D2F1P0-B1H2-X3-L3K2", "C3D2F1P0-B2H4-X0-L6K0", "C3D2F1P1-B0H1-X0-L5K1", "C3D2F1P2-B0H3-X3-L7K2", "C3D2F1P2-B2H2-X3-L7K1", "C3D2F1P3-B0H0-X1-L1K0", "C3D2F2P0-B1H0-X0-L0K0",
    "C3D2F2P1-B0H0-X3-L7K0", "C3D2F2P1-B1H3-X1-L6K2", "C3D2F2P1-B2H3-X3-L1K1", "C3D2F2P2-B1H0-X1-L5K1", "C3D2F2P3-B0H4-X3-L2K2", "C3D2F2P3-B2H3-X1-L4K1", "C3D2F3P0-B0H0-X3-L4K1", "C3D2F3P0-B2H4-X1-L5K0", "C3D2F3P1-B0H4-X0-L6K2", "C3D2F3P2-B2H1-X0-L2K0", "C3D2F3P3-B1H2-X0-L4K0", "C3D2F3P3-B2H1-X1-L3K2")


def any_wanted():
    return pairs_wanted(ANY, HEADS)


def read_wake():
    read_pairs("R", DRAWN, BOTH)


def read_any():
    read_pairs("P", ANY, HEADS)


# R3. The four laws that nearly stood still and had the most kinds of lives once springs and veins had woken them, in R1 and R2.
AWAKE = ("C4F2P0-B0H2-X3-L4K0", "C4F2P0-B0H2-X0-L5K0", "C4F2P0-B0H3-X0-L2K0", "C4F2P2-B0H4-X0-L0K0")
LAND = {"16,384 tokens, 4,096 steps": (16384, 8, 4096), "four times longer": (16384, 8, 16384), "four times larger": (65536, 32, 4096)}


def last_wanted():
    for tokens, springs, steps in LAND.values():
        for law in AWAKE:
            for seed in range(7, 13):
                yield tokens, address(law, tokens, seed, more=f"-Ce{springs}-Cv1"), steps


def read_last():
    seen = stored("R")
    read = {"agents": "agents", "kinds of lives": "life_kinds", "births": "births", "median age": "median_age", "largest hub": "top_hub", "links/agent": "links_per_agent", "in loops": "in_core", "widest tenth": "vein_top"}
    for law in AWAKE:
        rows = {name: [seen.get((address(law, tokens, s, more=f"-Ce{springs}-Cv1"), steps)) for s in range(7, 13)] for name, (tokens, springs, steps) in LAND.items()}
        table(law, rows, read)
        print("   busy, by the steps of each case: " + ", ".join(f"{name} {sum(bool(r) and beauty.busy(r, LAND[name][2]) for r in v)}" for name, v in rows.items() if None not in v))


def wanted():
    for branch, why, runs in (("P", "what do the missing rules of the older projects do?", rules_wanted), ("P", "the second rules of the first Graph of Life", second_wanted),
                              ("R", "food that comes up at springs and runs through veins", springs_wanted), ("Q", "do minds made of rules grow?", grow_wanted),
                              ("R", "do springs and veins wake up worlds that stand still?", wake_wanted), ("P", "does a coalition counted by heads stop the rich?", heads_wanted),
                              ("R", "do worlds with springs and veins stay awake?", last_wanted), ("P", "does a head count change laws drawn by chance?", any_wanted)):
        for tokens, address, steps in runs():
            yield branch, why, address, steps


if __name__ == "__main__":
    {"rules": read_rules, "second": read_second, "grow": read_grow, "springs": read_springs, "heads": read_heads, "any": read_any, "wake": read_wake, "last": read_last, "draw": draw}[sys.argv[1]]()
