"""Branch U: every question once more from scratch, over all settings. Worlds are drawn by chance, never picked from an older result.

    python3.12 lab/fresh.py choose           U1: draws the worlds and writes them to notebook/data/fresh-brains-chosen.json. Done once
    python3.12 lab/fresh.py more             U1: draws 100 more, as the plan asks if fewer than 40 live in all three ways. Done once
    python3.12 lab/fresh.py play [workers]   U1: plays them, one line for each world in notebook/data/fresh-brains.jsonl
    python3.12 lab/fresh.py                  U1: does the size of a brain matter?
"""
import json, math, os, random, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import healthy

HERE = healthy.HERE
CHOSEN, STORE = (f"{HERE}/notebook/data/fresh-brains{x}" for x in ("-chosen.json", ".jsonl"))
TOKENS, STEPS, WORLDS, PATIENCE = 4096, 1024, 100, 1800
LARGE = "50-45-40-35-30"
# Four ways to play each drawn world. The two small ones differ only in luck: that is the measure for all other differences.
KINDS = {"large": f"hidden_layers={LARGE}", "small": "hidden_layers=16", "small again": "hidden_layers=16", "our net": "minds=4"}
READ = {"agents": "agents", "births": "births", "gini": "inequality", "life_kinds": "kinds of lives", "links_per_agent": "links for each agent", "in_core": "share in loops", "clustering": "neighbours that are linked", "distance": "steps between two agents"}


def draw(luck, options, brains):
    """One world. Each of the six large questions gets its large answer with even chances, else each of the others is as likely. Every second other setting is drawn anew,
    all values alike; the rest has its usual value. What does not go together is drawn again."""
    while True:
        want = {p: luck.choice([v for v in options[p] if v != healthy.LARGE[p]]) if luck.random() < 0.5 else healthy.LARGE[p] for p in healthy.PARTS}
        if brains:
            want["minds"] = "brain"
        more = ",hidden_layers=16" if want["minds"] == "brain" else ",allow_handover=off" if want["births"] == "shares" else ""
        world = healthy.name(f"gol-1,total_tokens={TOKENS};" + ",".join(f"{k}={v}" for k, v in want.items()) + more)
        if world:
            break
    fixed = healthy.parts(world)
    for setting in luck.sample([s for s in options if s not in healthy.PARTS and s != "hidden_layers"], len(options) - len(healthy.PARTS) - 1):
        if luck.random() < 0.5:
            now = healthy.changed(world, setting, luck.choice(options[setting]))
            if now and healthy.parts(now) == fixed:
                world = now
    return world


def choose(chosen=(), seed=1001):
    luck, options, chosen, most = random.Random(seed), healthy.options(), list(chosen), len(chosen) + WORLDS
    while len(chosen) < most:
        world, seed = draw(luck, options, True), 5000 + len(chosen)
        four = {}
        for kind, change in KINDS.items():
            four[kind] = healthy.name(f"{world};{change},seed={seed + 500 * (kind == 'small again')}")
        # Our net is not asked all that a brain is asked, so there it may have no answer.
        if healthy.parts(four["our net"] or world)["minds"] == "brain": four["our net"] = None
        chosen.append(four)
    json.dump(chosen, open(CHOSEN, "w"), indent=0)
    print(len(chosen), "worlds,", sum(c["our net"] is not None for c in chosen), "of them also with our net")


def asked():
    return sum(a is not None for four in json.load(open(CHOSEN)) for a in four.values())


def rows(store=STORE):
    return [json.loads(l) for l in open(store) if l.endswith("\n")] if os.path.exists(store) else []


def play(workers):
    run([(k, a, STEPS) for four in json.load(open(CHOSEN)) for k, a in four.items() if a], workers, STORE, PATIENCE)


def run(jobs, workers, store, patience, also=(), lives=False):
    """Plays what is missing: kind, address, steps. The readings at the last step are kept, and those at the steps in `also`, with their random twins.
    With `lives` also how many agents lead each kind of life, at every doubling of the age."""
    have, lock = {(r["address"], r.get("steps", STEPS)) for r in rows(store)}, threading.Lock()
    todo = [j for j in jobs if j[1:] not in have]
    print(len(todo), "worlds to play", flush=True)

    def one(job):
        kind, address, steps = job
        line = {"kind": kind, "address": address, "steps": steps}
        try:
            out = subprocess.run(["nice", "-n", "19", healthy.GOL2, "run", address, str(steps), *([str(min(also) if also else 2 ** 63)] if also or lives else []), *(["lives"] if lives else [])], capture_output=True, text=True, timeout=patience)
            if out.returncode:
                print(job, out.stderr[-600:], file=sys.stderr, flush=True)
                return
            *looks, end = [json.loads(x) for x in out.stdout.splitlines()]
            line |= {"end": end["end"], "step": end["step"], "seconds": end["seconds"], "readings": looks[-1]["readings"] if looks else {}}
            if lives: line["lives"] = {str(x["step"]): x["lives"] for x in looks}
            if also: line["before"] = {str(x["step"]): x["readings"] for x in looks if x["step"] in also}
        except subprocess.TimeoutExpired:
            line |= {"end": "too slow", "step": None, "seconds": patience, "readings": {}}
        with lock, open(store, "a") as f:
            f.write(json.dumps(line) + "\n")
    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, todo))


def dust(row):
    """Whether agents are left, but none of their pieces has 50. The reading `agents` counts the largest piece only, `all_agents` everybody."""
    r = row["readings"]
    return row["end"] in ("asked", "still") and r.get("agents", 0) < 50 <= r.get("all_agents", 0)


def alive(row):
    """The world goes on, and its largest piece has 50 agents or more."""
    return row["end"] == "asked" and row["readings"].get("agents", 0) >= 50


def read():
    seen = {r["address"]: r for r in rows()}
    fours = [{k: seen.get(a) for k, a in four.items()} for four in json.load(open(CHOSEN))]
    for other in ("large", "our net"):
        compare([f for f in fours if f[other] and f["small"] and f["small again"]], other)


def compare(have, other):
    """How far worlds played in one way lie from the small ones, against how far two small ones lie apart."""
    if not have:
        return
    slow = sum("too slow" in (f[k]["end"] for k in (other, "small", "small again")) for f in have)
    have = [f for f in have if "too slow" not in (f[k]["end"] for k in (other, "small", "small again"))]
    lives = {k: sum(alive(f[k]) for f in have) for k in ("small", "small again", other)}
    print(f"\n{other} against small: {len(have)} worlds, {slow} left out as too slow. Alive at the end: " + ", ".join(f"{k} {n}" for k, n in lives.items())
          + f". Seconds in the middle: {statistics.median(f['small']['seconds'] for f in have):.1f} small, {statistics.median(f[other]['seconds'] for f in have):.1f} {other}")
    both = [f for f in have if all(alive(f[k]) for k in (other, "small", "small again"))]
    if len(both) < 10:
        print("too few worlds live in all three"); return
    print(f"{len(both)} live in all three. Places from 0 to 1 among all of them:  shift   sure to    apart   apart by luck")
    for key, label in READ.items():
        v = {k: [f[k]["readings"].get(key) or 0 for f in both] for k in (other, "small", "small again")}
        every = sorted(x for l in v.values() for x in l)
        place = lambda x: (sum(y < x for y in every) + sum(y <= x for y in every)) / 2 / len(every)
        p = {k: list(map(place, l)) for k, l in v.items()}
        # Against the mean of the two small ones, so that luck counts half.
        shift = [a - (b + c) / 2 for a, b, c in zip(p[other], p["small"], p["small again"])]
        sure = 2 * statistics.stdev(shift) / math.sqrt(len(shift))
        apart = statistics.mean((abs(a - b) + abs(a - c)) / 2 for a, b, c in zip(p[other], p["small"], p["small again"]))
        luck = statistics.mean(abs(b - c) for b, c in zip(p["small"], p["small again"]))
        print(f"  {label:<56}{statistics.mean(shift):+7.3f}  ± {sure:.3f}  {apart:7.3f}  {luck:7.3f}{'  BIG' if abs(statistics.mean(shift)) >= 0.1 or apart - luck >= 0.05 else ''}")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": play(int(sys.argv[2]) if len(sys.argv) > 2 else 4)
    else: {"choose": choose, "more": lambda: choose(json.load(open(CHOSEN))[:WORLDS], 1002), "read": read}[what]()
