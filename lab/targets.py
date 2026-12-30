"""What the first engine did, so that the new one can be held against it. Played once with `gol2-one`, a copy of the engine as it was on 30 December 2026.

    python3.12 lab/targets.py play [workers]   plays them, one line for each world in notebook/data/targets.jsonl
    python3.12 lab/targets.py                  what they look like, middle of six seeds

17 worlds that the author found interesting (lab/interesting.json), the three examples of the first project, 20 small laws and 20 worlds drawn by chance (from U1).
"""
import json, os, random, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import healthy

HERE = healthy.HERE
STORE, STEPS, PATIENCE = f"{HERE}/notebook/data/targets.jsonl", 1024, 3600
SHOW = ["agents", "links_per_agent", "births", "gini", "in_core", "clustering", "distance", "top_hub", "life_kinds", "median_age"]


def worlds():
    liked = [("liked", x["world"], int(x["world"].rsplit("-S", 1)[1])) for x in json.load(open(f"{HERE}/lab/interesting.json"))]
    old = [("example", healthy.name(f"{k},total_tokens=10000"), 1) for k in ("gol-1", "B1", "B2")]
    laws = subprocess.run([healthy.GOL2, "laws"], capture_output=True, text=True, check=True).stdout.split()
    luck = random.Random(3012)
    small = [("small", healthy.name(f"{x},total_tokens=4096,founders=1000,seed=1"), 1) for x in luck.sample(laws, 20)]
    drawn = [row["address"] for row in map(json.loads, open(f"{HERE}/notebook/data/fresh-brains.jsonl")) if row["kind"] == "small" and row["end"] == "asked" and row["readings"].get("agents", 0) >= 50]
    return liked + old + small + [("drawn", x, 1) for x in luck.sample(sorted(set(drawn)), 20)]


def jobs():
    """The author's own seed first, then five others. Seed by seed, so that all can be read early."""
    return [(kind, healthy.name(f"{x};seed={first if k == 0 else 50000 + k}"), k) for k in range(6) for kind, x, first in worlds()]


def rows():
    return [json.loads(x) for x in open(STORE)] if os.path.exists(STORE) else []


def play(workers):
    have, lock = {r["address"] for r in rows()}, threading.Lock()
    todo = [j for j in jobs() if j[1] not in have]
    print(len(todo), "worlds to play", flush=True)

    def one(job):
        kind, address, k = job
        try:
            out = subprocess.run(["nice", "-n", "19", healthy.GOL2, "run", address, str(STEPS), str(2 ** 63), "lives"], capture_output=True, text=True, timeout=PATIENCE)
        except subprocess.TimeoutExpired:
            print("too slow", address, file=sys.stderr, flush=True)
            return
        if out.returncode:
            print(address, out.stderr[-400:], file=sys.stderr, flush=True)
            return
        *looks, end = map(json.loads, out.stdout.splitlines())
        with lock, open(STORE, "a") as f:
            f.write(json.dumps({"kind": kind, "seed": k, **end, "looks": [{"step": x["step"], **{a: b for a, b in x["readings"].items() if not a.startswith("twin.")}} for x in looks]}) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, todo))


def read():
    seen = {r["address"]: r for r in rows()}
    for kind, x, first in worlds():
        six = [seen[a] for k in range(6) if (a := healthy.name(f"{x};seed={first if k == 0 else 50000 + k}")) in seen]
        if not six: continue
        say = lambda k: statistics.median(r["looks"][-1].get(k) or 0 for r in six)
        print(f"{kind:8}{len(six)} seeds  live on {sum(r['end'] == 'asked' for r in six)}  " + "  ".join(f"{k} {say(k):.3g}" for k in SHOW) + f"   {x}")


if __name__ == "__main__":
    if "play" in sys.argv: play(int(sys.argv[2]) if len(sys.argv) > 2 else 2)
    else: read()
