"""U12: can we tell from the rules alone what becomes of a world? The forecast is written down before the worlds are played.

    python3.12 lab/fate.py learn            learns from all worlds drawn before, and says how well that works on worlds it did not see
    python3.12 lab/fate.py choose           draws new worlds and writes them with their forecasts to notebook/data/fresh-fate-chosen.json. Done once
    python3.12 lab/fate.py play [workers]   plays them, one line for each world in notebook/data/fresh-fate.jsonl
    python3.12 lab/fate.py                  compares forecasts and worlds
    python3.12 lab/fate.py few              how good that is, against another seed and against forecasts from a few settings

The forecast adds up one number for each answer a world gives, and in the larger form also one for each two answers of the six large questions.
"""
import itertools, json, os, random, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import fresh, healthy, pairs, shared, singles

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-fate{x}" for x in ("-chosen.json", ".jsonl"))
# The answers of the old worlds, so that the engine is asked only once. May be deleted.
KEPT = f"{healthy.HERE}/engine/target/lab/fate-answers.json"
WORLDS, STEPS, PATIENCE, LEAST, PULLS = 400, 1024, 1800, 15, (3, 30, 300)
# What is forecast, and among which worlds.
ASKED = {"lives": None, "clumping over the twin": shared.over, "kinds of lives": lambda r: r.get("life_kinds"), "births": lambda r: r.get("births")}


def answers(address, options):
    return {s: v[0] for s, v in healthy.told(address).items() if v[1] and s in options}


def known():
    """Every world drawn by chance before: its answers, its reading, and which draw it comes from, so that a pair is never split."""
    options = healthy.options()
    draw = {a: ("U5", i) for i, p in enumerate(json.load(open(pairs.CHOSEN))) for a in p.values()}
    draw |= {a: (q, i) for q, two in json.load(open(singles.CHOSEN)).items() for i, p in enumerate(two) for a in p}
    rows = list({r["address"]: r for store in (shared.STORE, pairs.STORE, singles.STORE) for r in fresh.rows(store)}.values())
    have = json.load(open(KEPT)) if os.path.exists(KEPT) else {}
    new = [r["address"] for r in rows if r["address"] not in have]
    with ThreadPoolExecutor(3) as pool: have |= zip(new, pool.map(lambda a: answers(a, options), new))
    if new: json.dump(have, open(KEPT, "w"))
    told = [have[r["address"]] for r in rows]
    return told, rows, [draw.get(r["address"], ("U3", r["address"])) for r in rows]


def columns(told, wide):
    """The answers that at least a few worlds give."""
    count = {}
    for t in told:
        for c in cells(t, wide): count[c] = count.get(c, 0) + 1
    return [c for c, n in sorted(count.items()) if n >= LEAST]


def cells(told, wide):
    out = [f"{s}={v}" for s, v in told.items()]
    if wide: out += [f"{a}={told[a]} & {b}={told[b]}" for a, b in itertools.combinations(healthy.PARTS, 2) if a in told and b in told]
    return out


def table(told, names, wide):
    at, x = {c: i for i, c in enumerate(names)}, np.zeros((len(told), len(names)))
    for k, t in enumerate(told):
        for c in cells(t, wide):
            if c in at: x[k, at[c]] = 1
    return x


def fit(x, y, pull, yes_or_no):
    """One number for each column, pulled towards 0. Newton's steps if the question is yes or no, else least squares."""
    x = np.hstack([np.ones((len(x), 1)), x])
    hold, w = np.diag([0.0] + [pull] * (x.shape[1] - 1)) + 1e-9 * np.eye(x.shape[1]), np.zeros(x.shape[1])
    if not yes_or_no: return np.linalg.solve(x.T @ x + hold, x.T @ y)
    for _ in range(7):
        p = 1 / (1 + np.exp(-x @ w))
        w += np.linalg.solve((x * (p * (1 - p))[:, None]).T @ x + hold, x.T @ (y - p) - hold @ w)
    return w


def say(x, w, yes_or_no):
    s = w[0] + x @ w[1:]
    return 1 / (1 + np.exp(-s)) if yes_or_no else s


def right(said, was):
    """Of all pairs of worlds that differ, how many the forecast puts in the right order. By chance one half."""
    said, was = np.asarray(said, float), np.asarray(was, float)
    good = every = 0
    for s, w in zip(said, was):
        less = said[was < w]
        good, every = good + (less < s).sum() + (less == s).sum() / 2, every + len(less)
    return float(good / every)


def wanted(what, rows):
    """Which worlds can be asked, and what came out."""
    if what == "lives": return list(range(len(rows))), np.array([float(fresh.alive(r)) for r in rows])
    some = [i for i, r in enumerate(rows) if fresh.alive(r) and ASKED[what](r["readings"]) is not None]
    return some, np.array(shared.places([ASKED[what](rows[i]["readings"]) for i in some]))


def learn():
    """For each question the form and the pull that do best on worlds that were kept aside, fifth by fifth."""
    told, rows, draw = known()
    order = sorted(set(draw), key=str)
    random.Random(1011).shuffle(order)
    fold = {d: i % 5 for i, d in enumerate(order)}
    fold = np.array([fold[d] for d in draw])
    print(len(rows), "worlds from", len(order), "draws")
    best = {}
    for what in ASKED:
        some, y = wanted(what, rows)
        mine, f, yes, tried = [told[i] for i in some], fold[some], what == "lives", []
        for wide in (False, True):
            names = columns(mine, wide)
            x = table(mine, names, wide)
            for pull in PULLS:
                out = np.zeros(len(y))
                for k in range(5): out[f == k] = say(x[f == k], fit(x[f != k], y[f != k], pull, yes), yes)
                tried.append((right(out, y), float(((out > 0.5) == y).mean()) if yes else 0, wide, pull))
        score, hits, wide, pull = max(tried)
        print(f"{what:<24} {len(y)} worlds: {score:.3f} of the pairs in the right order{f', {hits:.1%} told right, always saying the same {max(y.mean(), 1 - y.mean()):.1%}' if yes else ''}; {'also two answers together' if wide else 'single answers'}, pull {pull}. The other form at best {max(t[0] for t in tried if t[2] != wide):.3f}")
        best[what] = (wide, pull)
    return told, rows, best


def choose():
    told, rows, best = learn()
    luck, options, new = random.Random(1012), healthy.options(), []
    while len(new) < WORLDS:
        if world := healthy.name(f"{fresh.draw(luck, options, False)};seed={80000 + len(new)}"): new.append(world)
    theirs, said = [answers(a, options) for a in new], {}
    for what, (wide, pull) in best.items():
        some, y = wanted(what, rows)
        mine = [told[i] for i in some]
        names = columns(mine, wide)
        w = fit(table(mine, names, wide), y, pull, what == "lives")
        said[what] = say(table(theirs, names, wide), w, what == "lives")
        top = sorted(zip(w[1:], names))
        print(f"  {what}: speaks most against it: {', '.join(n for _, n in top[:4])}; most for it: {', '.join(n for _, n in top[:-5:-1])}")
    json.dump([{"address": a} | {k: round(float(v[i]), 4) for k, v in said.items()} for i, a in enumerate(new)], open(CHOSEN, "w"), indent=0)
    print(len(new), "new worlds;", int((said["lives"] > 0.5).sum()), "are said to live")


def jobs():
    return [("fate", c["address"], STEPS) for c in json.load(open(CHOSEN))] if os.path.exists(CHOSEN) else []


def read():
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    have = [c for c in json.load(open(CHOSEN)) if c["address"] in seen]
    rows = [seen[c["address"]] for c in have]
    print(f"{len(have)} of {len(jobs())} worlds are played, {sum(r['seconds'] for r in rows) / 3600:.1f} hours")
    if len(have) < 20: return
    luck = np.random.default_rng(1)
    for what in ASKED:
        some, y = wanted(what, rows)
        said = np.array([have[i][what] for i in some])
        if len(y) < 20: print(f"{what}: too few"); continue
        again = [right(said[k], y[k]) for k in (luck.integers(0, len(y), len(y)) for _ in range(200))]
        print(f"{what:<24} {len(y)} worlds: {right(said, y):.3f} of the pairs in the right order, 95 of 100 times between {np.quantile(again, 0.025):.3f} and {np.quantile(again, 0.975):.3f}" + (f"; {((said > 0.5) == y).mean():.1%} told right, always saying the same {max(y.mean(), 1 - y.mean()):.1%}" if what == "lives" else ""))
        if what == "lives":
            for low in (0, 0.2, 0.4, 0.6, 0.8):
                in_ = (said >= low) & (said < low + 0.2 + (low == 0.8))
                if in_.any(): print(f"    said {low:.0%} to {low + 0.2:.0%}: {in_.sum():3} worlds, {y[in_].mean():.0%} live")


def few():
    """How good is that? Against the same world with another seed, and with only a few settings to go by. Read after the result."""
    seen = {r["address"]: r for r in fresh.rows(singles.STORE)}
    two = [[seen[a] for a in p] for p in json.load(open(singles.CHOSEN))["luck"] if all(a in seen for a in p)]
    print(f"the same world with another seed: {len(two)} pairs")
    print(f"  lives: {sum(fresh.alive(a) == fresh.alive(b) for a, b in two) / len(two):.1%} told right, {right([float(fresh.alive(a)) for a, _ in two], [float(fresh.alive(b)) for _, b in two]):.3f} of the pairs in the right order")
    both = [p for p in two if all(map(fresh.alive, p))]
    for what in list(ASKED)[1:]:
        v = [x for p in both if None not in (x := [ASKED[what](r["readings"]) for r in p])]
        print(f"  {what}: {right([a for a, _ in v], [b for _, b in v]):.3f}, {len(v)} pairs")
    told, rows, _ = known()
    options, seen = healthy.options(), {r["address"]: r for r in fresh.rows(STORE)}
    new = [seen[c["address"]] for c in json.load(open(CHOSEN)) if c["address"] in seen]
    with ThreadPoolExecutor(3) as pool: theirs = list(pool.map(lambda r: answers(r["address"], options), new))
    for what in ASKED:
        (some, y), (his, z) = wanted(what, rows), wanted(what, new)
        mine, them, yes = [told[i] for i in some], [theirs[i] for i in his], what == "lives"
        left, used, line = sorted({s for t in mine for s in t}), [], []
        # Settings are taken one after the other, each time the one that helps most on the old worlds. The new ones only judge.
        for _ in range(5):
            def score(names_used, a=mine, b=mine, w=y):
                cut = lambda l: [{s: v for s, v in t.items() if s in names_used} for t in l]
                names = columns(cut(a), False)
                return right(say(table(cut(b), names, False), fit(table(cut(a), names, False), y, 30, yes), yes)[::1 if b is not mine else 5], w[::1 if b is not mine else 5])
            best = max(left, key=lambda s: score(used + [s]))
            used.append(best); left.remove(best)
            line.append(f"{best} {score(used, mine, them, z):.3f}")
        print(f"{what}, new worlds with one setting more each time: " + ", ".join(line), flush=True)


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": fresh.run(jobs(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE)
    else: {"learn": learn, "choose": choose, "read": read, "few": few}[what]()
