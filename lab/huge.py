"""V1: can we foresee a world with 1,048,576 tokens from smaller ones of the same law?

    python3.12 lab/huge.py ask [HOW]          puts the worlds with 262,144 tokens in the queue (branch V). Needs U19. `ask million`: those with 1,048,576
    python3.12 lab/huge.py foresee [workers]  says how the largest worlds will look, into notebook/data/huge-foreseen.jsonl. Refuses once one of them is played
    python3.12 lab/huge.py play [workers]     plays what waits in the queue, with two hours for each world
    python3.12 lab/huge.py                    reads what there is

Three ways to foresee the network of the largest world:
- last    it looks like the world that is four times smaller
- line    each number of its shape goes on as it went over the last three sizes, in a straight line over the logarithm of the size
- cousin  the graph of 3DWorldGen that looks most like the world four times smaller, grown with four times the points
What is foreseen is held against the real world by the distance of engine/src/shape.rs. Two marks stand beside it: how far two seeds of the largest world are
apart, and how far a network by chance is, in which everybody has as many links as in the real one.
"""
import json, os, random, re, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import larger, shape_scales, worlds

STORE, MANY, ROUNDS, LONGEST = f"{worlds.ROOT}/notebook/data/huge-foreseen.jsonl", 24, 150, 7200
SEEDS, SLOW = (7001, 7003), 3600  # a law is left out if its largest world would take longer than this, in seconds


def laws(db):
    """Laws of U19 that live in all sizes from both starts, and whose largest world can be played in an hour. So many of them by chance."""
    some = [w for w, f in larger.families(db).items() if all(r for line in f for r in line)]
    ms = lambda w: db.execute("select ms from runs where world=? and steps=?", (larger.sized(w, 16, SEEDS[0]), larger.STEPS)).fetchone()[0]
    quick = [w for w in some if ms(w) * 16 * larger.STEPS / 1000 <= SLOW]
    print(f"{len(some)} laws live in all sizes, {len(quick)} of them are quick enough", file=sys.stderr)
    return sorted(random.Random(2100).sample(quick, min(MANY, len(quick))))


def shape(db, world):
    r = db.execute("select * from runs where world=? and steps=? and state='done' and ending='asked'", (world, larger.STEPS)).fetchone()
    return (json.loads(r["shape"]), json.loads(r["readings"])) if r else None


def ladder(db, law):
    """The shapes in the sizes 1, 4, 16 and 64 times. The last one is the middle of two seeds."""
    small = [shape(db, larger.sized(law, k, SEEDS[0])) for k in larger.TIMES]
    last = [s for n in SEEDS if (s := shape(db, larger.sized(law, 64, n)))]
    if not all(small) or not last: return None
    mid = lambda part: {k: statistics.mean(s[part][k] for s in last if s[part].get(k) is not None) for k in last[0][part] if last[0][part][k] is not None}
    return [s[0] for s in small] + [mid(0)], [s[1] for s in small] + [mid(1)]


def went_on(values, times):
    """The next value of three, each four times larger than the one before. A share stays a share."""
    at = lambda v: np.log(max(v, 1e-9)) if times else v
    a, b, c = map(at, values[-3:])
    d = (a + b + c) / 3 + (c - a)  # the line through three points at -1, 0 and 1, read at 2
    d = float(np.exp(d)) if times else d
    return min(max(d, 0.0), 1.0) if max(values) <= 1 else max(d, 0.0)


def line(shapes, table):
    out = {}
    for r in table:
        if r["name"] == "spread" or r["compared"] == "told": continue
        values = [(s.get(r["name"]) or 0) + (r["added"] if r["compared"] == "times" else 0) for s in shapes]
        out[r["name"]] = went_on(values, r["compared"] == "times") - (r["added"] if r["compared"] == "times" else 0)
    marks = {m: went_on([s[m] for s in shapes], False) for m in shape_scales.MARKS}
    return out | {m: v / max(sum(marks.values()), 1e-9) for m, v in marks.items()}


def grown(number, times):
    """The graph of 3DWorldGen with so many times more points."""
    return re.sub(r"(-N)(\d+)", lambda m: f"{m[1]}{int(m[2]) * times}", number)


def foresee(workers):
    db = worlds.connect()
    wanted = laws(db)
    played = [w for w in wanted if shape(db, larger.sized(w, 256, SEEDS[0]))]
    have = {json.loads(l)["law"] for l in open(STORE)} if os.path.exists(STORE) else set()
    if played and len(have) < len(wanted): raise SystemExit("A largest world is played already, so nothing can be foreseen any more.")
    table, lock = shape_scales.table(), threading.Lock()

    def one(law):
        mine = worlds.connect()
        two = ladder(mine, law)
        if not two: return
        shapes, readings = two
        got = subprocess.run(["nice", "-n", "19", "timeout", "5400", worlds.LIFE, "cousin", larger.sized(law, 64, SEEDS[0]), str(larger.STEPS), str(ROUNDS)], capture_output=True, text=True)
        found = json.loads(got.stdout) if got.returncode == 0 else {}
        counts = {k: [r.get(k) or 0 for r in readings] for k in ("all_agents", "life_kinds")}
        out = {"law": law, "last": shapes[-1], "line": line(shapes, table), "cousin": found.get("best"), "verdict": found.get("cousin"), "distance": found.get("distance"),
               "agents": went_on(counts["all_agents"], True), "life_kinds": went_on(counts["life_kinds"], True), "before": counts}
        with lock, open(STORE, "a") as f: f.write(json.dumps(out) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, [w for w in wanted if w not in have]))


def by_chance(links, seed=1):
    """A network in which everybody has as many links as here, and is linked with anybody. The few double ones fall away."""
    ends = np.random.default_rng(seed).permutation(np.asarray(links).ravel()).reshape(-1, 2)
    return np.unique(np.sort(ends[ends[:, 0] != ends[:, 1]], axis=1), axis=0)


def measured(links):
    return shape_scales.shape(links=links)


def read():
    db, table = worlds.connect(), shape_scales.table()
    print(f"{'agents':>8} {'foreseen':>9}   last   line cousin | two seeds, by chance    kinds of lives: before, now (foreseen)    law")
    out = []
    for l in open(STORE) if os.path.exists(STORE) else []:
        f = json.loads(l)
        real = [s for n in SEEDS if (s := shape(db, larger.sized(f["law"], 256, n)))]
        if not real: continue
        cache = f"{os.path.dirname(worlds.PATH)}/huge"
        os.makedirs(cache, exist_ok=True)
        path = f"{cache}/{re.sub('[^A-Za-z0-9.]', '_', f['law'])}.json"
        if not os.path.exists(path):
            links = [tuple(map(int, x.split())) for x in subprocess.run([worlds.LIFE, "links", larger.sized(f["law"], 256, SEEDS[0]), str(larger.STEPS)], capture_output=True, text=True).stdout.splitlines()]
            cousin = [tuple(map(int, x.split())) for x in shape_scales.gol2("grow", grown(f["cousin"], 4), "links").splitlines()] if f["cousin"] else []
            json.dump({"chance": measured(by_chance(links)), "cousin": measured(cousin) if cousin else None}, open(path, "w"))
        more = json.load(open(path))
        away = lambda s: shape_scales.apart(table, {k: v or 0 for k, v in s.items()}, {k: v or 0 for k, v in real[0][0].items()}) if s else float("nan")
        r = {"law": f["law"], "agents": real[0][1]["all_agents"], "foreseen": f["agents"], "last": away(f["last"]), "line": away(f["line"]), "cousin": away(more["cousin"]),
             "seeds": away(real[1][0]) if len(real) > 1 else float("nan"), "chance": away(more["chance"]), "kinds": (f["before"]["life_kinds"][-1], real[0][1].get("life_kinds") or 0, f["life_kinds"])}
        out.append(r)
        print(f"{r['agents']:8.0f} {r['foreseen']:9.0f}  {r['last']:.3f}  {r['line']:.3f}  {r['cousin']:.3f} |     {r['seeds']:.3f}      {r['chance']:.3f}     {r['kinds'][0]:.1f}, {r['kinds'][1]:.1f} ({r['kinds'][2]:.1f})   {r['law']}")
    if not out: return
    n, mid = len(out), lambda k: statistics.median(r[k] for r in out if r[k] == r[k])
    print(f"\n{n} laws. In the middle: last {mid('last'):.3f}, line {mid('line'):.3f}, cousin {mid('cousin'):.3f}, two seeds {mid('seeds'):.3f}, by chance {mid('chance'):.3f}")
    count = lambda yes: sum(bool(yes(r)) for r in out)
    print(f"V1a. The line is nearer than the last size in {count(lambda r: r['line'] < r['last'])} of {n}")
    print(f"V1b. The line is nearer than chance in {count(lambda r: r['line'] < r['chance'])} of {n}")
    print(f"V1c. The middle distance of the line is {mid('line') / mid('seeds'):.1f} times that of two seeds")
    print(f"V1d. The grown cousin is nearer than chance in {count(lambda r: r['cousin'] < r['chance'])} of {n}, and nearer than the line in {count(lambda r: r['cousin'] < r['line'])}")
    print(f"V1e. The number of agents was foreseen within 5% in {count(lambda r: abs(r['foreseen'] / r['agents'] - 1) <= 0.05)} of {n}. Kinds of lives are {statistics.median(r['kinds'][1] / r['kinds'][0] for r in out if r['kinds'][0]):.2f} times as many as in the world four times smaller, in the middle")


if __name__ == "__main__":
    what, db = sys.argv[1] if len(sys.argv) > 1 else "", worlds.connect()
    workers = next((int(a) for a in sys.argv[2:] if a.isdigit()), 2)
    if what == "ask":
        times = 256 if "million" in sys.argv else 64
        if times == 256: assert os.path.exists(STORE), "first say what will come"
        for law in [json.loads(l)["law"] for l in open(STORE)] if times == 256 else laws(db): worlds.ask(db, [larger.sized(law, times, n) for n in SEEDS], larger.STEPS, "V", f"{times} times larger", 200 + times)
    elif what == "foresee": foresee(workers)
    elif what == "play":
        worlds.LONGEST, worlds.PATIENCE = LONGEST, 4 * LONGEST
        threads = [threading.Thread(target=worlds.worker, args=(True, True)) for _ in range(workers)]
        [t.start() for t in threads]
        [t.join() for t in threads]
    else: read()
