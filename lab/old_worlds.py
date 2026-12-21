"""Reads the new measures on the old project's recorded worlds (its Experiment 8).

    python3.12 lab/old_worlds.py            every world not read yet
    python3.12 lab/old_worlds.py table      what was read

Nothing is written to the old project. Readings go to notebook/data/old-worlds.jsonl.
"""
import glob, gzip, json, os, re, statistics, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUNS = os.path.join(os.path.dirname(ROOT), "GraphOfLife", "GraphOfLifeRuns")
OUT = os.path.join(ROOT, "notebook", "data", "old-worlds.jsonl")
SIZES = [800 * 2 ** k for k in range(10)]
LOOKS = [149, 299, 599]  # iterations; two pictures an iteration, the second is its end


def worlds():
    for t in SIZES:
        found = {}
        for d in sorted(glob.glob(f"{RUNS}/B1-{t}-*")):
            m = re.fullmatch(rf"B1-{t}(-[0-9a-f]{{6}})?-s00([123])", os.path.basename(d))
            if m and os.path.isdir(d + "/frames"):
                found.setdefault(int(m[2]), d)
        for seed, d in sorted(found.items()):
            for look in LOOKS:
                yield t, seed, look, f"{d}/frames/frame_{2 * look + 1:05d}.json.gz"


def read(job):
    t, seed, look, path = job
    if not os.path.exists(path):
        return None
    with gzip.open(path, "rt") as f:
        frame = json.load(f)
    links = "\n".join(f"{e[0]} {e[1]}" for e in frame["edges"])
    out = subprocess.run(["nice", "-n", "19", f"{ROOT}/engine/target/release/gol2", "read"],
                         input=links, capture_output=True, text=True, check=True).stdout
    return {"world": f"B1-{t}-s{seed:03d}", "tokens": t, "seed": seed, "iteration": look, "readings": json.loads(out)}


def rows():
    return [json.loads(l) for l in open(OUT)] if os.path.exists(OUT) else []


def table():
    done = rows()
    for name in ("order", "clump_links", "around", "clump_links_4", "clump_links_16", "clump_links_64", "clump_triangles", "clump_core", "shared", "agents", "links_per_agent", "clustering", "dimension", "distance", "top_hub", "kinds_2", "levels"):
        print(f"\n{name}: world, then its random twin (median of the worlds at each iteration)")
        for t in SIZES:
            cells = []
            for look in LOOKS:
                here = [r["readings"] for r in done if r["tokens"] == t and r["iteration"] == look]
                if here:
                    cells.append(" / ".join(f"{statistics.median(r.get(k, float('nan')) for r in here):9.3f}" for k in (name, "twin." + name)))
            print(f"{t:>7}  " + "   |   ".join(cells))


if __name__ == "__main__":
    if sys.argv[1:] == ["table"]:
        table()
        sys.exit()
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    have = {(r["world"], r["iteration"]) for r in rows()}
    todo = [j for j in worlds() if (f"B1-{j[0]}-s{j[1]:03d}", j[2]) not in have]
    print(len(todo), "to read")
    with ThreadPoolExecutor(4) as pool, open(OUT, "a") as f:
        for r in pool.map(read, todo):
            if r:
                f.write(json.dumps(r) + "\n")
                f.flush()
