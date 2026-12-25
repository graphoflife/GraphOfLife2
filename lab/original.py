"""Branch S: runs the program of the first Graph of Life itself, not our copy of its rules.

    python3.12 lab/original.py check          does it give the world that the old project recorded? 3,200 tokens, seed 1
    python3.12 lab/original.py play [workers] S1: the worlds that are still missing
    python3.12 lab/original.py                S1: reads them
    python3.12 lab/original.py links [workers] S8: more links at the start, in larger worlds. Plays what is missing and reads it
    python3.12 lab/original.py alike [workers] S9: do brains that change make worlds alike? Twelve new seeds
    python3.12 lab/original.py settled [workers] S10: the same as the first project asked it, in worlds that have settled

The old folder is an archive. Its files are copied to a temporary folder first, and nothing is written to it.
Readings go to notebook/data/original.jsonl, one line for each look at a world.
"""
import glob, json, os, random, shutil, statistics, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor, as_completed

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MAIN = HERE.split("/.claude/")[0]
OLD = os.path.join(os.path.dirname(MAIN), "GraphOfLife")
GOL2 = f"{HERE}/engine/target/release/gol2"
STORE = f"{HERE}/notebook/data/original.jsonl"
TOKENS, SEEDS, LOOKS = 3200, range(1, 7), (50, 100, 150, 200)
# What is changed in the settings of the old baseline B1, as its book names them. Nothing: 32 founders with 100 tokens and 4 links, every fifth link moved.
KINDS = {
    "as it was": {},
    "no link moved": {"rewire_p": 0.0},
    "our ring": {"n_nodes": TOKENS // 4, "k_neighbors": 2, "rewire_p": 0.0},
    "minds never change": {"mutation_probability": 0.0},
}

ONE = """
import json, subprocess, sys
import GraphOfLife
from gol_config import SimConfig
job = json.loads(sys.argv[1])
world = GraphOfLife.new_world(SimConfig(**{**job["settings"], "total_tokens": job["tokens"], "seed": job["seed"], **job["change"]}))
born = 0
for now in range(1, max(job["looks"]) + 1):
    if world.is_extinct():
        break
    before = world.next_agent_id
    world.step(record_decisions=False)
    born += world.next_agent_id - before
    if now in job["looks"]:
        links = "\\n".join(f"{a} {b}" for a, b in world.G.edges())
        read = json.loads(subprocess.run([job["gol2"], "read"], input=links, capture_output=True, text=True, check=True).stdout)
        held = sorted(world.tokens.values())
        read["gini"] = sum((2 * i - len(held) + 1) * x for i, x in enumerate(held)) / (len(held) * sum(held))
        read["born"] = born
        print(json.dumps({"kind": job["kind"], "tokens": job["tokens"], "seed": job["seed"], "iteration": now, "readings": read}), flush=True)
else:
    sys.exit()
print(json.dumps({"kind": job["kind"], "tokens": job["tokens"], "seed": job["seed"], "iteration": now, "readings": None}))
"""


def play(jobs, workers=4):
    settings = json.load(open(f"{OLD}/book/experiments/B1.json"))["settings"]
    with tempfile.TemporaryDirectory() as folder:
        for path in glob.glob(f"{OLD}/*.py"):
            shutil.copy(path, folder)
        with open(f"{folder}/one.py", "w") as f:
            f.write(ONE)
        quiet = {**os.environ, "OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "PYTHONDONTWRITEBYTECODE": "1"}

        def one(job):
            out = subprocess.run(["nice", "-n", "19", sys.executable, "one.py", json.dumps({**job, "gol2": GOL2, "settings": settings})], cwd=folder, env=quiet, capture_output=True, text=True)
            if out.returncode:
                print(job, out.stderr[-800:])
            return [json.loads(line) for line in out.stdout.splitlines()]
        with ThreadPoolExecutor(workers) as pool:
            # Whichever is done first is kept first, so that a stop loses as little as possible.
            for done in as_completed([pool.submit(one, job) for job in jobs]):
                yield done.result()


def rows():
    return [json.loads(line) for line in open(STORE)] if os.path.exists(STORE) else []


# S8. The start of a world of 409,600 tokens had 40 links for each founder. Here it stands in a world of 12,800.
MANY = {"founders with 4 links": {}, "founders with 40 links": {"k_neighbors": 40}}
LARGE, MANY_LOOKS = 12800, (50, 100, 150)


# S9. The question of G-E07 with new seeds.
ALIKE, NEW = {k: KINDS[k] for k in ("as it was", "minds never change")}, range(7, 19)


# S10. As G-E07 asked it: larger worlds, and the mean size of each world once it has settled.
SETTLED, WHOLE = {"as it was": {}, "minds never change": {"mutation_sparsity": 0.0}}, 10000
SETTLED_SEEDS, SETTLED_LOOKS = range(31, 43), tuple(range(500, 1001, 50))


def missing(kinds, tokens, looks, seeds=SEEDS):
    have = {(r["kind"], r["tokens"], r["seed"]) for r in rows() if r["iteration"] == looks[-1] or r["readings"] is None}
    return [{"kind": k, "tokens": tokens, "seed": s, "change": c, "looks": looks} for s in seeds for k, c in kinds.items() if (k, tokens, s) not in have]


def store(jobs, workers):
    with open(STORE, "a") as f:
        for lines in play(jobs, workers):
            f.writelines(json.dumps(line) + "\n" for line in lines)
            f.flush()


def read_many():
    from export import ratio
    seen = {(r["kind"], r["seed"], r["iteration"]): r["readings"] for r in rows() if r["tokens"] == LARGE}
    print("clumping over the twin, middle of the worlds that live (each world), and links for each agent")
    for look in MANY_LOOKS:
        for kind in MANY:
            live = [r for s in SEEDS if (r := seen.get((kind, s, look))) and r["agents"] >= 20]
            v = sorted(ratio(r) or 0 for r in live)
            if live:
                print(f"  {look:>4} iterations   {kind:<24} {len(live)}/{len(SEEDS)} live   {statistics.median(v):5.2f} ({', '.join(f'{x:.2f}' for x in v)})   {statistics.median(r['links_per_agent'] for r in live):.2f}")


def spreads(kinds, seeds):
    """How much worlds of one kind differ in size: standard deviation over mean, living worlds only."""
    seen = {(r["kind"], r["seed"], r["iteration"]): r["readings"] for r in rows() if r["tokens"] == TOKENS}
    for look in LOOKS:
        for kind in kinds:
            n = [r["agents"] for s in seeds if (r := seen.get((kind, s, look))) and r["agents"] >= 20]
            if len(n) > 1:
                print(f"  {look:>4} iterations   {kind:<20} {len(n)}/{len(seeds)} live   spread {statistics.stdev(n) / statistics.mean(n):.2f}   agents {sorted(n)}")


def read_settled():
    seen = {(r["kind"], r["seed"], r["iteration"]): r["readings"] for r in rows() if r["tokens"] == WHOLE}
    spread, sizes = lambda n: statistics.stdev(n) / statistics.mean(n), []
    print("mean number of agents from iteration 500 to 1,000, worlds that live")
    for kind in SETTLED:
        whole = [[seen.get((kind, s, look)) for look in SETTLED_LOOKS] for s in SETTLED_SEEDS]
        n = [statistics.mean(r["agents"] for r in v) for v in whole if all(v)]
        if len(n) > 1:
            print(f"  {kind:<20} {len(n)}/{len(SETTLED_SEEDS)} live   spread {spread(n):.2f}   without the smallest and the largest {spread(sorted(n)[1:-1]):.2f}   agents {sorted(map(round, n))}")
            sizes.append([x / statistics.mean(n) for x in n])
    if len(sizes) == 2:
        # Mixed by chance: how often is the gap between two groups as large as this one?
        luck, k = random.Random(1), len(sizes[0])
        times, seen_gap, everybody = 20000, spread(sizes[1]) / spread(sizes[0]), sizes[0] + sizes[1]
        hits = sum(luck.shuffle(everybody) or spread(everybody[k:]) / spread(everybody[:k]) >= seen_gap for _ in range(times))
        print(f"  {seen_gap:.1f} times as large. By chance alone a gap like this comes in {hits / times:.1%} of cases")


def check():
    kept = next(r for r in map(json.loads, open(f"{HERE}/notebook/data/old-worlds.jsonl")) if (r["tokens"], r["seed"], r["iteration"]) == (3200, 1, 149))["readings"]
    # The old project counted iterations from 0.
    ours = next(play([{"kind": "check", "tokens": 3200, "seed": 1, "change": {}, "looks": [150]}]))[-1]["readings"]
    for key in ("agents", "links", "in_core", "clustering", "distance"):
        print(f"{key:<12} recorded {kept.get(key)}   played now {ours.get(key)}")


def read():
    seen = {(r["kind"], r["seed"], r["iteration"]): r["readings"] for r in rows() if r["tokens"] == TOKENS}
    for look in LOOKS:
        print(f"\nafter {look} iterations, middle of the worlds that live\nkind                 live   agents (fewest, most)   links/agent   in loops   clustering   inequality   births so far")
        for kind in KINDS:
            v = [seen.get((kind, s, look)) for s in SEEDS]
            live = [r for r in v if r and r["agents"] >= 20]
            if not live:
                continue
            mid = lambda key: statistics.median(r.get(key, 0) for r in live)
            print(f"{kind:<20} {len(live)}/{len(SEEDS)}  {mid('agents'):6.0f} ({min(r['agents'] for r in live)}, {max(r['agents'] for r in live)})   {mid('links_per_agent'):10.2f}   {mid('in_core'):8.2f}   {mid('clustering'):9.3f}   {mid('gini'):9.2f}   {mid('born'):9.0f}")


if __name__ == "__main__":
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 4
    if "check" in sys.argv:
        check()
    elif "play" in sys.argv:
        store(missing(KINDS, TOKENS, LOOKS), workers)
    elif "links" in sys.argv:
        store(missing(MANY, LARGE, MANY_LOOKS), workers)
        read_many()
    elif "alike" in sys.argv:
        store(missing(ALIKE, TOKENS, LOOKS, NEW), workers)
        spreads(ALIKE, NEW)
    elif "settled" in sys.argv:
        store(missing(SETTLED, WHOLE, SETTLED_LOOKS, SETTLED_SEEDS), workers)
        read_settled()
    else:
        read()
        print("\nhow much worlds of one kind differ in size")
        spreads(KINDS, SEEDS)
