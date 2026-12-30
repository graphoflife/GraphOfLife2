"""U10, U11, U13, U14 and U15: five questions that earlier looks at drawn worlds left open.

    python3.12 lab/later.py choose U10           draws the worlds and writes them to notebook/data/fresh-U10-chosen.json. Done once for each
    python3.12 lab/later.py play U10 [workers]   plays them, one line for each world in notebook/data/fresh-U10.jsonl
    python3.12 lab/later.py U10                  reads what there is
    python3.12 lab/later.py fair U10             counts kinds of lives again, among as many agents in the large worlds as in the small ones

U10: do worlds that held more kinds of lives when larger do so again with new seeds?
U11: what does a world lose without the one rule that sees the whole network, and does it help if the neighbours of the dead join hands?
U13: springs together with veins, small games with and without a move that never loses, and a small net in place of a list of answers.
U14: do minds that change make worlds alike?
U15: does variety go on growing, in the worlds where it grew in U10?
"""
import collections, itertools, json, math, os, random, statistics, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import bigger, fresh, healthy, pairs, shared, singles, variety

STEPS, PATIENCE = 1024, 7200
SMALL, LARGE = bigger.SMALL, bigger.LARGE
files = lambda q: tuple(f"{healthy.HERE}/notebook/data/fresh-{q}{x}" for x in ("-chosen.json", ".jsonl"))
chosen = lambda q: json.load(open(files(q)[0])) if os.path.exists(files(q)[0]) else None
kinds = lambda r: (r["readings"].get("life_kinds") or 0.0) if fresh.alive(r) else 0.0


def many(one, parts=4):
    """Draws in several threads. Each has its own luck, so the draw does not hang on their order."""
    with ThreadPoolExecutor(3) as pool: return [x for part in pool.map(one, range(parts)) for x in part]


def sure(shifts):
    """How many of its own errors a mean lies from 0."""
    return statistics.mean(shifts) / pairs.error(shifts) if len(shifts) >= 20 else 0.0


# U10
RISE, U10_OTHERS, U10_SEEDS = 1.4, 40, (11000, 12000, 13000)


def u10_choose():
    seen = {r["address"]: r for r in fresh.rows(bigger.STORE)}
    two = [(r, b) for r in bigger.living() if (b := seen.get(bigger.sized(r["address"], LARGE))) and fresh.alive(b)]
    rose = [r["address"] for r, b in two if kinds(b) >= RISE * kinds(r)]
    rest = sorted({r["address"] for r, _ in two} - set(rose))
    return {"rose": rose, "others": random.Random(1010).sample(rest, U10_OTHERS)}


def u10_jobs(c):
    return [(k, bigger.sized(a, t, n), STEPS) for n in U10_SEEDS for k, worlds in c.items() for a in worlds for t in (SMALL, LARGE)]


def u10_read(c, seen):
    for kind, worlds in c.items():
        done = [a for a in worlds if all(bigger.sized(a, t, n) in seen for t in (SMALL, LARGE) for n in U10_SEEDS)]
        rows = {a: [[seen[bigger.sized(a, t, n)] for n in U10_SEEDS] for t in (SMALL, LARGE)] for a in done}
        middle = {a: [statistics.median(map(kinds, three)) for three in rows[a]] for a in done}
        live = [a for a in done if min(middle[a]) > 0]
        again = sorted((a for a in live if middle[a][1] >= RISE * middle[a][0]), key=lambda a: -middle[a][1])
        print(f"\n{kind}: {len(done)} of {len(worlds)} worlds are played, {len(live)} live in both sizes, {len(again)} hold {RISE} times as many kinds again, {len(again) / max(1, len(done)):.0%}")
        if live: print(f"  the middle rise: {statistics.median(middle[a][1] / middle[a][0] for a in live):.2f}")
        for a in again:
            big = [r["readings"] for r in rows[a][1] if fresh.alive(r)]
            say = lambda k: statistics.median(r.get(k) or 0 for r in big)
            print(f"  {middle[a][0]:5.1f} -> {middle[a][1]:5.1f}   agents {say('agents'):6.0f}   births {say('births'):.3f}   in loops {say('in_core'):.2f}   largest hub {say('top_hub'):.3f}   {a}")


# The worlds of U10 that still hold more kinds of lives after the fair count.
FAIR = f"{healthy.HERE}/notebook/data/fresh-U10-fair.json"


def lives_of(address):
    """The kind of life of every agent at the end, as engine/src/measure.rs counts it: tokens, links and age, each within the same doubling."""
    out = subprocess.run(["nice", "-n", "19", healthy.GOL2, "agents", address, str(STEPS)], capture_output=True, text=True, check=True).stdout
    return [tuple((int(x) + 1).bit_length() - 1 for x in line.split()) for line in out.splitlines()]


def counted(lives):
    n = len(lives)
    return math.exp(-sum(k / n * math.log(k / n) for k in collections.Counter(lives).values())) if n else 0.0


def u10_fair(workers=2):
    """Few agents always show too few kinds. So as many agents as the small world has are drawn by chance from the large one, 50 times, and counted again."""
    c, seen = chosen("U10"), {r["address"]: r for r in fresh.rows(files("U10")[1])}
    rows = lambda a, t: [seen[bigger.sized(a, t, n)] for n in U10_SEEDS]
    middle = lambda a, t: statistics.median(map(kinds, rows(a, t)))
    rose = [(k, a) for k, worlds in c.items() for a in worlds if middle(a, SMALL) > 0 and middle(a, LARGE) >= RISE * middle(a, SMALL)]

    def one(job):
        small, large = job
        if not (fresh.alive(small) and fresh.alive(large)): return 0.0, 0.0
        every, luck = lives_of(large["address"]), random.Random(1)
        # The list must give the stored reading again, or it lists other agents than the readings count.
        if abs(counted(every) - large["readings"]["life_kinds"]) > 0.01 * large["readings"]["life_kinds"]: return None, None
        n = min(len(lives_of(small["address"])), len(every))
        return counted(every), statistics.mean(counted(luck.sample(every, n)) for _ in range(50))
    with ThreadPoolExecutor(workers) as pool: got = list(pool.map(one, [p for _, a in rose for p in zip(rows(a, SMALL), rows(a, LARGE))]))
    left, still = collections.Counter(), set()
    for i, (kind, a) in enumerate(rose):
        three = got[3 * i:3 * i + 3]
        if any(g[0] is None for g in three): print(f"  the list does not fit the reading: {a}"); continue
        fair, small = statistics.median(g[1] for g in three), middle(a, SMALL)
        left[kind] += fair >= RISE * small
        if fair >= RISE * small: still.add(a)
        print(f"  {small:5.1f} -> {statistics.median(g[0] for g in three):5.1f}, with as many agents counted {fair:5.1f}, {fair / small:.2f} times{'   STILL' if fair >= RISE * small else ''}   {kind}   {a}", flush=True)
    json.dump(sorted(still), open(FAIR, "w"), indent=0)
    print(f"still {RISE} times as many: {dict(left)} of {dict(collections.Counter(k for k, _ in rose))}")
    # With a fixed number of founders a larger world begins emptier, so it may still be filling up.
    fixed = lambda a: ":" not in healthy.told(a)["founders"][0]
    every = [a for worlds in c.values() for a in worlds if min(middle(a, SMALL), middle(a, LARGE)) > 0]
    for title, some in (("the number of founders is fixed", [a for a in every if fixed(a)]), ("founders grow with the world", [a for a in every if not fixed(a)])):
        print(f"{title}: {len(some)} worlds live in both sizes, {sum(a in still for a in some)} hold still {RISE} times as many")


# U11
U11 = {"whole view": "cull=largest,mend_on_death=off", "nothing": "cull=off,mend_on_death=off", "join hands": "cull=off,mend_on_death=on"}


def u11_choose():
    def part(p):
        luck, options, out = random.Random(1300 + p), healthy.options(), []
        while len(out) < 40:
            world = fresh.draw(luck, options, False)
            if healthy.parts(world)["deaths"] != "estate": continue
            three = {w: healthy.name(f"{world};{c},seed={50000 + 1000 * p + len(out)}") for w, c in U11.items()}
            told = [healthy.told(a) for a in three.values() if a]
            differ = {k for t in told for k in t if t[k][0] != told[0][k][0] and (t[k][1] or told[0][k][1])}
            if len(set(three.values()) - {None}) == 3 and differ == {"cull", "mend_on_death"}: out.append(three)
        return out
    return many(part)


def u11_jobs(c):
    return [(w, bigger.sized(a, t), STEPS) for three in c for w, a in three.items() for t in (SMALL, LARGE)]


def u11_read(c, seen):
    have = [{w: [seen[bigger.sized(a, t)] for t in (SMALL, LARGE)] for w, a in three.items()} for three in c if all(bigger.sized(a, t) in seen for a in three.values() for t in (SMALL, LARGE))]
    print(f"{len(have)} of {len(c)} worlds are played in all ways and sizes")
    if not have: return
    grows = {w: [bigger.passes(*map(bigger.clumps, h[w])) for h in have] for w in U11}
    for w in U11: print(f"  {w:<11} live with {SMALL} tokens {sum(fresh.alive(h[w][0]) for h in have)}, with {LARGE} {sum(fresh.alive(h[w][1]) for h in have)}; seem to grow {sum(grows[w])}")
    for a, b in itertools.combinations(U11, 2):
        only = [sum(x and not y for x, y in zip(grows[p], grows[q])) for p, q in ((a, b), (b, a))]
        print(f"\n== {b} against {a}, {LARGE} tokens. Grows only with {a}: {only[0]}, only with {b}: {only[1]}. In its own errors: {(only[1] - only[0]) / math.sqrt(max(1, sum(only))):+.1f}")
        two = [[h[a][1], h[b][1]] for h in have]
        if all(any(fresh.alive(p[k]) for p in two) for k in (0, 1)): pairs.compare(two, (a, b))
        else: print("  in one of the two ways nothing lives")
    # Read after the result. Joined hands keep a death from breaking the network, but a strict cut still breaks it.
    def strict(h):
        told = healthy.told(h["nothing"][0]["address"])
        return told["links"][0] == "lapse" and told["prune_needs"][0] == "0" and told["prune_after"][0] != "never"
    cut = [strict(h) for h in have]
    for title, some in (("every unused link is cut", [h for h, c in zip(have, cut) if c]), ("no strict cuts", [h for h, c in zip(have, cut) if not c])):
        n = {w: sum(fresh.alive(h[w][1]) for h in some) for w in U11}
        only = [sum(fresh.alive(h[a][1]) and not fresh.alive(h[b][1]) for h in some) for a, b in (("whole view", "join hands"), ("join hands", "whole view"))]
        print(f"\n{title}, {len(some)} worlds. Live with {LARGE} tokens: {n}. Only with the whole view {only[0]}, only with joined hands {only[1]}: {(only[1] - only[0]) / math.sqrt(max(1, sum(only))):+.1f} errors")
        print(f"  dust: {({w: sum(fresh.dust(h[w][1]) for h in some) for w in U11})}; seem to grow: {({w: sum(bigger.passes(*map(bigger.clumps, h[w])) for h in some) for w in U11})}")
    for h in have:
        for w, two in h.items():
            for r in two:
                if fresh.alive(r) and not variety.missed(r["readings"]): print(f"healthy, {w}: {r['address']}, agents {r['readings']['agents']}, births {r['readings']['births']:.4f}, kinds of lives {r['readings']['life_kinds']:.1f}")


# U13
def games():
    """The games of engine/src/games.rs in the same order, as tables of who beats whom."""
    out = []
    for moves in (2, 3, 4):
        cells = list(itertools.combinations(range(moves), 2))
        def code(g, order): return sum((2 if g[order[a]][order[b]] < 0 else g[order[a]][order[b]]) * 3 ** k for k, (a, b) in enumerate(cells))
        for number in range(3 ** len(cells)):
            g = [[0] * moves for _ in range(moves)]
            for k, (a, b) in enumerate(cells):
                v = number // 3 ** k % 3
                g[a][b] = -1 if v == 2 else v
                g[b][a] = -g[a][b]
            if all(code(g, o) >= number for o in itertools.permutations(range(moves))): out.append(g)
    return out


def with_safe(safe):
    """The games with four moves in which somebody can lose, and in which some move never loses, or none."""
    return [i for i, g in enumerate(games()) if len(g) == 4 and any(map(any, g)) and any(min(row) >= 0 for row in g) == safe]


U13 = {
    "land": ("R", "contested=food", lambda luck: {"even land": "springs=0,veins=off", "both": "springs=8,veins=on"}),
    "safe moves": ("D", "contested=moves", lambda luck: {"all can lose": f"game_of_moves={luck.choice(with_safe(False))}", "one is safe": f"game_of_moves={luck.choice(with_safe(True))}"}),
    "net": ("F", "", lambda luck: {"list": "minds=2", "small net": "minds=4"}),
}


def u13_choose():
    def part(number):
        question = list(U13)[number]
        _, need, ways = U13[question]
        luck, options, out, tried = random.Random(1400 + number), healthy.options(), [], 0
        while len(out) < singles.WORLDS:
            tried, seed = tried + 1, 60000 + 1000 * number + len(out)
            if two := singles.pair(healthy.name(f"{fresh.draw(luck, options, False)};seed={seed}"), seed, need, ways(luck)): out.append((question, two))
        print(f"{question}: {len(out)} pairs from {tried} drawn worlds", flush=True)
        return out
    out = collections.defaultdict(list)
    for question, two in many(part, len(U13)): out[question].append(two)
    return out


def u13_jobs(c):
    return [(q, a, STEPS) for k in range(singles.WORLDS) for q, two in c.items() if k < len(two) for a in two[k]]


def u13_read(c, seen):
    for q, two in c.items():
        have = [[seen[a] for a in p] for p in two if all(a in seen for a in p)]
        print(f"\n== {q}: {len(have)} of {len(two)} pairs are played")
        if all(any(fresh.alive(p[k]) for p in have) for k in (0, 1)): pairs.compare(have, tuple(U13[q][2](random.Random(0))))
        both = [p for p in have if all(map(fresh.alive, p))]
        if q == "land": print(f"  awake, with at least 1 birth for 1,000 agents and step: {[sum(p[k]['readings']['births'] >= 0.001 for p in both) for k in (0, 1)]} of {len(both)}")
        if q == "safe moves": decided(have, both)


def decided(have, both):
    """A game with a safe move has fewer pairs of moves in which somebody wins. Is that the reason, and not the safe move?"""
    table, game = games(), lambda r: int(healthy.told(r["address"])["game_of_moves"][0])
    wins = lambda r: sum(abs(x) for row in table[game(r)] for x in row) // 2
    count = [(wins(a), wins(b), a, b) for a, b in both]
    print(f"  pairs of moves with a winner, of 6: {statistics.mean(c[0] for c in count):.1f} where all can lose, {statistics.mean(c[1] for c in count):.1f} with a safe move")
    for title, some in (("at most one pair fewer with the safe move", [c for c in count if c[0] - c[1] <= 1]), ("at least two fewer", [c for c in count if c[0] - c[1] >= 2])):
        for label in ("births", "life_kinds"):
            place = shared.places([r["readings"][label] for *_, a, b in some for r in (a, b)])
            shift = [y - x for x, y in zip(place[::2], place[1::2])]
            print(f"    {title}: {len(some)} worlds, {label} shift by {statistics.mean(shift):+.3f}, {statistics.mean(shift) / pairs.error(shift):+.1f} errors")


# U14
# How often a mind changes: brains and small minds each have a setting of their own for it.
U14 = {"never": {True: "mutation_probability=0", False: "mistakes=63"}, "change": {True: "mutation_probability=0.2", False: "mistakes=4"}}
# These only say how a mind changes, so they mean nothing where none does.
HOW = {"mutation_probability", "mistakes", "mutation_sparsity", "mutation_numbers", "mutation_noise_std", "inherited_step", "mutate_on_replication"}
U14_SEEDS = (0, 1000, 2000, 3000)
SPREAD = {"agents": lambda r: r["agents"], "births": lambda r: r["births"], "inequality": lambda r: r["gini"], "links for each agent": lambda r: r["links_per_agent"], "kinds of lives": lambda r: r["life_kinds"], "clumping over the twin": shared.over}


def u14_choose():
    def part(p):
        luck, options, out = random.Random(1500 + p), healthy.options(), []
        while len(out) < 30:
            world = healthy.name(f"{fresh.draw(luck, options, False)};living_minds=0,seed={70000 + 100 * p + len(out)}")
            if not world: continue
            brain = healthy.parts(world)["minds"] == "brain"
            two = {w: healthy.name(f"{world};{c[brain]}") for w, c in U14.items()}
            if None in two.values() or len(set(two.values())) < 2: continue
            a, b = map(healthy.told, two.values())
            if {k for k in a if a[k][0] != b[k][0] and (a[k][1] or b[k][1])} <= HOW: out.append(two)
        return out
    return many(part)


def u14_jobs(c):
    return [(w, bigger.sized(a, SMALL, n), STEPS) for n in U14_SEEDS for two in c for w, a in two.items()]


def u14_read(c, seen):
    have = [{w: [seen[bigger.sized(a, SMALL, n)] for n in U14_SEEDS] for w, a in two.items()} for two in c if all(bigger.sized(a, SMALL, n) in seen for a in two.values() for n in U14_SEEDS)]
    print(f"{len(have)} of {len(c)} worlds are played in both ways with all seeds")
    if not have: return
    lives = {w: [sum(map(fresh.alive, h[w])) for h in have] for w in U14}
    print(f"  worlds that live: never {sum(lives['never'])}, change {sum(lives['change'])} of {len(U14_SEEDS) * len(have)}; more seeds live in this many draws: never {sum(a > b for a, b in zip(*lives.values()))}, change {sum(a < b for a, b in zip(*lives.values()))}; difference in its errors {sure([(b - a) / len(U14_SEEDS) for a, b in zip(*lives.values())]):+.1f}")
    both = [h for h in have if all(sum(map(fresh.alive, h[w])) >= 3 for w in U14)]
    print(f"  at least 3 of 4 live in both ways: {len(both)}. How far worlds with the same rules lie apart, in places from 0 to 1:\n  {'':<26}  never  change   closer together in   shift in its errors")
    if len(both) < 20: print("  too few"); return
    every = [[] for _ in both]
    for label, value in SPREAD.items():
        cells = [(i, w, v) for i, h in enumerate(both) for w in U14 for r in h[w] if fresh.alive(r) and (v := value(r["readings"])) is not None]
        by = collections.defaultdict(list)
        for (i, w, _), p in zip(cells, shared.places([v for *_, v in cells])): by[i, w].append(p)
        kept = [i for i in range(len(both)) if all(len(by[i, w]) >= 3 for w in U14)]
        two = [[statistics.stdev(by[i, w]) for w in U14] for i in kept]
        for i, (a, b) in zip(kept, two): every[i].append(b - a)
        # The plain error: spreads are far smaller than 1, so the floor in `pairs.error` would hide even clear differences.
        shifts = [b - a for a, b in two]
        z = statistics.mean(shifts) / (statistics.stdev(shifts) / math.sqrt(len(shifts)) or 1) if len(shifts) > 1 else 0.0
        if len(two) >= 20: print(f"  {label:<26}{statistics.mean(a for a, _ in two):7.3f} {statistics.mean(b for _, b in two):7.3f}   never {sum(a < b for a, b in two):3}, change {sum(a > b for a, b in two):3}   {z:+.2f}{'   SHOWN' if abs(z) >= pairs.SURE else ''}")
    # Read after the result: all six readings in one, and brains apart from small minds.
    brain = [healthy.parts(h["never"][0]["address"])["minds"] == "brain" for h in both]
    for title, some in (("all worlds", [True] * len(both)), ("brains", brain), ("small minds", [not b for b in brain])):
        mean = [statistics.mean(e) for e, s in zip(every, some) if s]
        print(f"  all six readings in one, {title}: {len(mean)} draws, closer together with change in {sum(m < 0 for m in mean)}, shift {statistics.mean(mean):+.3f}, {statistics.mean(mean) / (statistics.stdev(mean) / math.sqrt(len(mean))):+.2f} errors")


# U15
SIZES, LONG, U15_OTHERS, U15_SEEDS = (4096, 16384, 65536), 4096, 10, tuple(range(21000, 27000, 1000))


def u15_choose():
    """The 20 worlds, and 10 by chance from those of U10 that lived in both sizes and did not rise."""
    seen, rose, c = {r["address"]: r for r in fresh.rows(files("U10")[1])}, json.load(open(FAIR)), chosen("U10")
    middle = lambda a, t: statistics.median(kinds(seen[bigger.sized(a, t, n)]) for n in U10_SEEDS)
    rest = sorted(a for worlds in c.values() for a in worlds if middle(a, SMALL) > 0 and 0 < middle(a, LARGE) < RISE * middle(a, SMALL))
    return {"rose": rose, "did not": random.Random(1015).sample(rest, U15_OTHERS)}


def u15_jobs(c):
    """Seed by seed, so that all can be read early."""
    return [(k, bigger.sized(a, t, n), LONG) for n in U15_SEEDS for k, worlds in c.items() for a in worlds for t in SIZES]


def among(counts, n, times=100):
    """Kinds of lives among n agents drawn by chance, the mean of many draws. So worlds with few and with many agents can be compared."""
    if sum(counts) <= n: return math.exp(-sum(k / sum(counts) * math.log(k / sum(counts)) for k in counts))
    part = np.random.default_rng(1).multivariate_hypergeometric(counts, n, times, method="marginals") / n
    return float(np.exp(-np.where(part > 0, part * np.log(np.where(part > 0, part, 1)), 0).sum(1)).mean())


def steps_up(sizes, step):
    """The middle number of kinds in each size, for each two sizes that follow each other. Both are counted among as many agents, as many as the smallest living world of the two has."""
    out = []
    for a, b in zip(sizes, sizes[1:]):
        living = [[r["lives"].get(step) if fresh.alive(r) else None for r in six] for six in (a, b)]
        n = min((sum(l) for six in living for l in six if l), default=0)
        out.append([statistics.median(among(l, n) if l else 0.0 for l in six) for six in living])
    return out


def u15_read(c, seen):
    for kind, worlds in c.items():
        done = [a for a in worlds if all(bigger.sized(a, t, n) in seen for t in SIZES for n in U15_SEEDS)]
        rows = {a: [[seen[bigger.sized(a, t, n)] for n in U15_SEEDS] for t in SIZES] for a in done}
        up = lambda two: two[0] > 0 and two[1] >= RISE * two[0]
        both = {a: steps_up(rows[a], str(LONG)) for a in done}
        print(f"\n{kind}: {len(done)} of {len(worlds)} are played with all seeds. {RISE} times as many kinds from {SIZES[0]} to {SIZES[1]} tokens: {sum(up(both[a][0]) for a in done)}, from {SIZES[1]} to {SIZES[2]}: {sum(up(both[a][1]) for a in done)}, in both steps: {sum(all(map(up, both[a])) for a in done)}")
        rise = lambda k: [both[a][k][1] / both[a][k][0] for a in done if both[a][k][0]]
        print(f"   the middle rise: {statistics.median(rise(0)):.2f} in {len(rise(0))} worlds, then {statistics.median(rise(1)):.2f} in {len(rise(1))}. Both steps above 1.1: {sum(all(x and y > 1.1 * x for x, y in both[a]) for a in done)}. "
              f"Counting a rise from nothing too: {sum(both[a][0][1] >= RISE * both[a][0][0] and both[a][0][1] > 0 for a in done)} in the first step, {sum(all(y > 0 and y >= RISE * x for x, y in both[a]) for a in done)} in both")
        for a in sorted(done, key=lambda a: -min(y / x if x else 0 for x, y in both[a])):
            say = lambda k: statistics.median([r["readings"].get(k) or 0 for r in rows[a][2] if fresh.alive(r)] or [0])
            early = steps_up(rows[a], "1024")[1]
            print("  " + ", then ".join(f"{x:5.1f} -> {y:5.1f} ({y / x if x else 0:.2f})" for x, y in both[a]) + f"   live {[sum(map(fresh.alive, six)) for six in rows[a]]}   last step at age 1,024: {early[1] / early[0] if early[0] else 0:.2f}   agents {say('agents'):6.0f}   births {say('births'):.4f}   largest hub {say('top_hub'):.3f}{'   BOTH' if all(map(up, both[a])) else ''}   {a}")


CHOOSE, JOBS, READ = ({q: globals()[f"{q.lower()}_{what}"] for q in ("U10", "U11", "U13", "U14", "U15")} for what in ("choose", "jobs", "read"))


def jobs(q):
    return list(dict.fromkeys(JOBS[q](c))) if (c := chosen(q)) else []


if __name__ == "__main__":
    q = next((a for a in sys.argv if a in CHOOSE), None)
    if not q: sys.exit(__doc__)
    if "choose" in sys.argv:
        json.dump(CHOOSE[q](), open(files(q)[0], "w"), indent=0)
        print(q, len(jobs(q)), "to play")
    elif "fair" in sys.argv: u10_fair()
    elif "play" in sys.argv: fresh.run(jobs(q), int(sys.argv[3]) if len(sys.argv) > 3 else 4, files(q)[1], 2 * PATIENCE if q == "U15" else PATIENCE, lives=q == "U15")
    else:
        rows = {r["address"]: r for r in fresh.rows(files(q)[1])}
        print(f"{len(rows)} of {len(jobs(q))} are played, {sum(r['seconds'] for r in rows.values()) / 3600:.1f} hours")
        READ[q](chosen(q), rows)
