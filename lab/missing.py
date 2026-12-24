"""Branches P, Q and R: the rules of the two older projects that were missing here, minds that grow, and springs with veins.

    python3.12 lab/design.py missing    asks for the worlds of P1, P2, Q1 and R1
    python3.12 lab/missing.py rules     P1: what does each of the missing rules do to a world?
    python3.12 lab/missing.py second    P2: the second set of rules of the first Graph of Life, whole and with one rule taken out
    python3.12 lab/missing.py grow      Q1: do minds made of rules grow, and do they read looks?
    python3.12 lab/missing.py springs   R1: what do springs and veins do where food runs downhill?
"""
import statistics, sys
import atlas, beauty, taste
from minds import differ

START = "-f32"
median = statistics.median


def address(law, tokens, seed, mind=None, rate="u4", more="", start=START):
    mind = mind or ("m3" if law[3] in "23" else "m2")
    return f"{law}-g{8 if law[0] == '1' else 0}-{mind}-{rate}-t{tokens}-s{seed}{start}{more}"


# P1. Three laws liked in the first round of the tournament, one for each kind of contest that has one, and three others that live long.
LAWS = ("300123110", "101103001", "402013010", "212303300", "323222332", "403004300")
RULES = {"-a7": "old age", "-b1": "two parents", "-b2": "two parents, the richest", "-i3": "infection", "-l8": "living minds change"}
SEEDS, TOKENS, STEPS = range(1, 7), 4096, 4096


def meant(law, rule):
    return rule != "-i3" or law[0] in "12"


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
B2, WHOLE, NET = "321212020", ("-a7", "-c10", "-h1"), "m4"
CASES = {"whole": WHOLE, "without old age": WHOLE[1:], "without a smallest child": (WHOLE[0], WHOLE[2]), "without home": WHOLE[:2], "none of the three": ()}
TOKENS2, STEPS2, SEEDS2 = 16384, 1024, range(1, 11)


def second_wanted():
    for rules in CASES.values():
        for seed in SEEDS2:
            yield TOKENS2, address(B2, TOKENS2, seed, NET, "u2", "".join(rules), "-f164"), STEPS2


def read_second():
    seen = stored("P")
    read = {"agents": "agents", "with one token": "poor", "Gini": "gini", "links/agent": "links_per_agent", "in loops": "in_core", "most cut off": "agent_cut", "dimension": "dimension", "births": "births"}
    table(f"{B2}, {TOKENS2:,} tokens, {STEPS2:,} steps, ten worlds each", {name: [seen.get((address(B2, TOKENS2, s, NET, "u2", "".join(rules), "-f164"), STEPS2)) for s in SEEDS2] for name, rules in CASES.items()}, read)


# Q1. Laws with a contest, and old age, because worlds in which nobody dies had no births after a while in a first look.
GROW = ("101103001", "212303300", "300123110", "323222332")
MINDS = {"remembers": ("m2", ""), "rules, no looks": ("m7", "-d12"), "rules and looks": ("m7", "")}
STEPS3 = 16384


def grow_address(law, seed, kind):
    mind, trial = MINDS[kind]
    return address(law, TOKENS, seed, mind, "u3", "-a7", trial + START)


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
FLOWS = ("402003020", "402013030", "402204320", "402002340")
WATER = {"as it is": "", "veins": "-v1", "8 springs": "-e8", "8 springs and veins": "-e8-v1", "1 spring and veins": "-e1-v1", "64 springs and veins": "-e64-v1"}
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


def wanted():
    for branch, why, runs in (("P", "what do the missing rules of the older projects do?", rules_wanted), ("P", "the second rules of the first Graph of Life", second_wanted),
                              ("R", "food that comes up at springs and runs through veins", springs_wanted), ("Q", "do minds made of rules grow?", grow_wanted)):
        for tokens, address, steps in runs():
            yield branch, why, address, steps


if __name__ == "__main__":
    {"rules": read_rules, "second": read_second, "grow": read_grow, "springs": read_springs}[sys.argv[1]]()
