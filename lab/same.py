"""Is our copy of the first Graph of Life the same algorithm? Its own program and our engine, side by side.

    python3.12 lab/same.py luck              both get the same luck: every number the old program draws is written down, and ours reads it.
                                             After each step both worlds must have the same agents, tokens and links, and the same readings.
    python3.12 lab/same.py play [workers]    S11: each with its own luck. Plays the worlds that are missing
    python3.12 lab/same.py                   S11: reads them

The old folder is an archive. Its files are copied to a temporary folder first, and nothing is written to it.
"""
import glob, json, math, os, shutil, statistics, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor, as_completed

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MAIN = HERE.split("/.claude/")[0]
OLD = os.path.join(os.path.dirname(MAIN), "GraphOfLife")
GOL2 = os.environ.get("GOL2", f"{HERE}/engine/target/release/gol2")

# Runs in the old folder's copy. `life` reads from the old program's own record of a step what `First::readings` counts in ours.
OLD_SIDE = '''
import json, struct, subprocess, sys
import numpy as np
import GraphOfLife
from gol_config import SimConfig


class Life:
    """Sums over the steps since the last look, and the state now."""
    def __init__(self):
        self.c = dict.fromkeys("agents players births given child_links handed starved aged cut_off won revolts spreads home staked links_cut".split(), 0)

    def add(self, birth, game):
        c = self.c
        c["agents"] += birth["nodes_before"]
        c["players"] += game["nodes_before"]
        for b in birth["decisions"]["births"]:
            c["births"] += 1
            c["given"] += b["invested"] / b["tokens_before"]
            c["child_links"] += len(b["links"])
            c["handed"] += len(b["handed_over"])
        for f in (birth, game):
            c["starved"] += f["cleanup"]["starved"]
            c["aged"] += f["cleanup"]["aged"]
            c["cut_off"] += f["cleanup"]["orphaned"]
        for w in game["decisions"]["winners"]:
            c["won"] += w["winner"] != w["node"]
            c["revolts"] += w.get("revolt", 0)
        for a in game["decisions"]["allocations"]:
            c["spreads"] += a["spread"]
            c["home"] += a["alloc"][0]
            c["staked"] += a["tokens"]
        c["links_cut"] += len(game["decisions"]["pruned_edges"])

    def read(self, frame):
        c = self.c
        part = lambda a, b: c[a] / max(c[b], 1)
        r = {"births": part("births", "agents"), "given": part("given", "births"), "child_links": part("child_links", "births"), "handed": part("handed", "births"),
             "starved": part("starved", "agents"), "aged": part("aged", "agents"), "cut_off": part("cut_off", "agents"), "won": part("won", "players"),
             "revolts": part("revolts", "players"), "spreads": part("spreads", "players"), "home": part("home", "staked"), "links_cut": part("links_cut", "players")}
        self.__init__()
        n, held = len(frame["ids"]), sorted(frame["tokens"])
        r["gini"] = sum((2 * i - n + 1) * t for i, t in enumerate(held)) / (n * sum(held))
        r["richest"] = held[-1] / sum(held)
        # The frame is taken before the clock moves on, ours after.
        r["age"] = sorted(frame["ages"])[n // 2] + 1
        _, many = np.unique(frame["brain_ids"], return_counts=True)
        r["kinds"], r["commonest"] = len(many) / n, int(many.max()) / n
        ends = np.bincount(np.array(frame["edges"], dtype=int).ravel(), minlength=1)
        r["most_links"] = int(ends.max())
        return r


class Taped:
    """The random numbers of the old program, each written down as it is drawn."""
    def __init__(self, seed):
        self.r, self.tape = REAL(seed), open("tape-%s" % sys.argv[2], "wb")

    def note(self, kind, values, n=None):
        v = np.ravel(np.asarray(values, dtype=float))
        self.tape.write(struct.pack("<dd", kind, len(v) if n is None else n) + v.astype("<f8").tobytes())
        return values

    def random(self, size=None): return self.note(1, self.r.random(size))
    def uniform(self, a, b, size): return self.note(2, self.r.uniform(a, b, size=size))
    def normal(self, a, b, size): return self.note(3, self.r.normal(a, b, size=size))
    def permutation(self, n): return self.note(5, self.r.permutation(n))
    def multinomial(self, n, p): return self.note(6, self.r.multinomial(n, p))

    def choice(self, of):
        # The tape holds which place was drawn, and as its length how many there were.
        k = int(self.r.randint(len(of)))
        v = np.zeros(len(of)); v[0] = k
        self.note(4, v)
        return of[k]


REAL = np.random.RandomState


def world(job, taped=False):
    cfg = SimConfig(**{**job["settings"], "total_tokens": job["tokens"], "seed": job["seed"], **job.get("change", {})})
    if taped:
        np.random.RandomState = Taped
        # Between equal rests the old program's sorting leaves the order open when there are more than 16. Here the first comes first.
        sort, np.argsort = np.argsort, lambda a: sort(a, kind="stable")
    w = GraphOfLife.new_world(cfg)
    return w
'''

LUCK = OLD_SIDE + '''
job = json.loads(sys.argv[1])
real_init = GraphOfLife.GraphOfLife.__init__
def init(self, G, cfg):
    open("links-%s" % sys.argv[2], "w").write("".join(f"{a} {b}\\n" for a, b in G.edges()))
    real_init(self, G, cfg)
GraphOfLife.GraphOfLife.__init__ = init
w, life = world(job, taped=True), Life()
for step in range(1, job["steps"] + 1):
    birth, game = w.step(record_decisions=True)
    life.add(birth, game)
    print(json.dumps({"step": step, "tokens": list(zip(game["ids"], game["tokens"])), "links": sorted(sorted(e) for e in game["edges"]), "readings": life.read(game)}))
w.rng.tape.close()
'''

# Settings, tokens, steps: both baselines, and each rule in which they differ on the other side of the fence.
TWINS = [("B1", {}, 3000, 12), ("B2", {}, 6000, 130), ("B2", {"valence": 0, "prune_needs": 0}, 3000, 40), ("B2", {"max_age": 9, "birth_links": 1, "prune_needs": 1}, 4000, 60),
         ("B1", {"mend_on_death": True, "message_prepass": False, "hidden_layers": [16], "message_amount": 8}, 3000, 40),
         ("B2", {"allow_handover": True, "message_prepass": True, "mutate_on_replication": False, "keep_home": 0.0, "min_child": 1}, 3000, 40),
         ("B1", {"incumbency": 1.5, "allow_revolutions": False, "hidden_layers": [16], "message_amount": 8}, 3000, 40)]


def spell(base, tokens, seed, change):
    say = lambda v: "-".join(map(str, v)) if isinstance(v, list) else str(v).lower()
    return " ".join([base, f"total_tokens={tokens}", f"seed={seed}", *(f"{k}={say(v)}" for k, v in change.items())])


def settings(base):
    return json.load(open(f"{OLD}/book/experiments/{base}.json"))["settings"]


def copy_old(folder, script):
    for path in glob.glob(f"{OLD}/*.py"):
        shutil.copy(path, folder)
    with open(f"{folder}/one.py", "w") as f:
        f.write(script)
    return {**os.environ, "OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "PYTHONDONTWRITEBYTECODE": "1"}


def luck(workers=4, only=None):
    with tempfile.TemporaryDirectory() as folder:
        quiet = copy_old(folder, LUCK)

        def one(k):
            base, change, tokens, steps = TWINS[k]
            job = {"settings": settings(base), "tokens": tokens, "seed": 100 + k, "steps": steps, "change": change}
            run = lambda *a: subprocess.run(["nice", "-n", "19", *a], cwd=folder, env=quiet, capture_output=True, text=True)
            old = run(sys.executable, "one.py", json.dumps(job), str(k))
            new = run(GOL2, "first-tape", spell(base, tokens, 100 + k, change), str(steps), f"links-{k}", f"tape-{k}")
            os.remove(f"{folder}/tape-{k}")
            if old.returncode:
                return k, f"the old program stopped: {old.stderr[-600:]}", 0
            a, b = ([json.loads(x) for x in o.stdout.splitlines()] for o in (old, new))
            for x, y in zip(a, b):
                for what in ("tokens", "links"):
                    if x[what] != y[what]:
                        return k, f"other {what} after step {x['step']}", 0
                far = [n for n, v in x["readings"].items() if abs(v - y["readings"][n]) > 2e-6]
                if far:
                    return k, f"other readings after step {x['step']}: " + ", ".join(f"{n} {x['readings'][n]:.6f} {y['readings'][n]:.6f}" for n in far), 0
            if len(b) != len(a):
                return k, f"ours stopped after step {len(b)}: {new.stderr[-600:]}", 0
            return k, None, len(a[-1]["tokens"])
        wrong = 0
        with ThreadPoolExecutor(workers) as pool:
            for k, why, agents in pool.map(one, only or range(len(TWINS))):
                base, change, tokens, steps = TWINS[k]
                wrong += why is not None
                print(f"{'DIFFERS' if why else 'same   '} {spell(base, tokens, 100 + k, change)}: " + (why or f"{steps} steps, {agents} agents at the end, every token and link alike"), flush=True)
        sys.exit(bool(wrong))


# ------------------------------------------------------------------ S11: each with its own luck
STORE = f"{HERE}/notebook/data/same.jsonl"
TOKENS, STEPS, EVERY = 10000, 1000, 100
SEEDS = {"old": range(201, 209), "new": range(301, 325)}
ALONE = OLD_SIDE + '''
import time
job = json.loads(sys.argv[1])
w, life, begun = world(job), Life(), time.time()
for step in range(1, job["steps"] + 1):
    birth, game = w.step(record_decisions=True)
    life.add(birth, game)
    if step % job["every"] == 0 or w.is_extinct():
        read = json.loads(subprocess.run([job["gol2"], "read"], input="\\n".join(f"{a} {b}" for a, b in game["edges"]), capture_output=True, text=True, check=True).stdout)
        read.update({f"life.{k}": v for k, v in life.read(game).items()})
        print(json.dumps({"step": step, "readings": read}), flush=True)
    if w.is_extinct():
        break
print(json.dumps({"end": "dead" if w.is_extinct() else "asked", "step": step, "seconds": round(time.time() - begun, 1)}))
'''


def rows():
    return [json.loads(l) for l in open(STORE)] if os.path.exists(STORE) else []


def play(workers):
    have = {(r["program"], r["base"], r["seed"]) for r in rows()}
    # The slow ones first, so that no worker waits at the end.
    jobs = [(p, b, s) for p in ("old", "new") for b in ("B1", "B2") for s in SEEDS[p] if (p, b, s) not in have]
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(workers) as pool, open(STORE, "a") as f:
        quiet = copy_old(folder, ALONE)

        def one(job):
            program, base, seed = job
            if program == "old":
                call = [sys.executable, "one.py", json.dumps({"settings": settings(base), "tokens": TOKENS, "seed": seed, "steps": STEPS, "every": EVERY, "gol2": GOL2})]
            else:
                call = [GOL2, "first", spell(base, TOKENS, seed, {}), str(STEPS), str(EVERY)]
            out = subprocess.run(["nice", "-n", "19", *call], cwd=folder, env=quiet, capture_output=True, text=True)
            if out.returncode:
                print(job, out.stderr[-600:], file=sys.stderr, flush=True)
                return None
            lines = [json.loads(x) for x in out.stdout.splitlines()]
            return {"program": program, "base": base, "seed": seed, "end": lines[-1]["end"], "steps": lines[-1]["step"], "seconds": lines[-1]["seconds"], "looks": lines[:-1]}
        for done in as_completed([pool.submit(one, j) for j in jobs]):
            if done.result():
                f.write(json.dumps(done.result()) + "\n")
                f.flush()


READINGS = [("agents", "agents"), ("links_per_agent", "links for each agent"), ("in_core", "share of agents in loops"), ("clustering", "neighbours that are linked"), ("distance", "steps between two agents"),
            ("life.most_links", "links of the best linked"), ("life.gini", "inequality of tokens"), ("life.richest", "share of the richest"), ("life.age", "middle age"),
            ("life.births", "births, for each agent and step"), ("life.given", "share of its tokens a parent gives"), ("life.child_links", "links chosen for a child"), ("life.handed", "links handed over to a child"),
            ("life.starved", "starved, for each agent and step"), ("life.aged", "died of age, the same"), ("life.cut_off", "cut off and dropped, the same"), ("life.won", "places won by another"), ("life.revolts", "places won by a revolt"),
            ("life.spreads", "agents that spread their tokens"), ("life.home", "tokens staked at home"), ("life.links_cut", "links cut, for each agent and step"), ("life.kinds", "different minds, for each agent"), ("life.commonest", "share of the commonest mind")]


def by_chance(a, b):
    """How often two groups drawn from the same worlds are as far apart in rank (Mann and Whitney, with ties)."""
    both = sorted(a + b)
    rank = {v: (both.index(v) + 1 + len(both) - both[::-1].index(v)) / 2 for v in set(both)}
    n, m = len(a), len(b)
    u, big = sum(rank[v] for v in a) - n * (n + 1) / 2, n + m
    ties = sum((c := both.count(v)) ** 3 - c for v in set(both))
    width = math.sqrt(n * m / 12 * (big + 1 - ties / (big * (big - 1))))
    return 1.0 if width == 0 else math.erfc(max(abs(u - n * m / 2) - 0.5, 0) / width / math.sqrt(2))


def read():
    all_rows, low = rows(), 0
    for base in ("B1", "B2"):
        side = {p: [r for r in all_rows if r["program"] == p and r["base"] == base] for p in SEEDS}
        live = {p: [r["looks"][-1]["readings"] for r in v if r["end"] == "asked"] for p, v in side.items()}
        if min(map(len, live.values())) < 3:
            continue
        print(f"\n{base}, {TOKENS} tokens, after {STEPS} steps: " + ", ".join(f"{len(live[p])} of {len(side[p])} worlds live in the {p} program ({statistics.median(r['seconds'] for r in side[p]):.0f} s each)" for p in SEEDS))
        print(f"{'middle world (the least, the most)':<38}{'first program':>28}{'this program':>28}   by chance")
        for key, name in READINGS:
            v = {p: [r.get(key, 0) for r in live[p]] for p in SEEDS}
            if max(map(max, v.values())) == 0:
                continue
            p = by_chance(v["old"], v["new"])
            low += p < 0.01
            show = lambda x: f"{x:.0f}" if x >= 100 else f"{x:.3g}"
            print(f"{name:<38}" + "".join(f"{show(statistics.median(v[q])) + ' (' + show(min(v[q])) + ', ' + show(max(v[q])) + ')':>28}" for q in SEEDS) + f"   {p:.3f}{' *' if p < 0.01 else ''}")
    print(f"\n{low} readings are further apart than chance gives in one of 100 cases")


if __name__ == "__main__":
    if "luck" in sys.argv:
        luck(only=[int(x) for x in sys.argv[2:]])
    elif "play" in sys.argv:
        play(int(sys.argv[2]) if len(sys.argv) > 2 else 4)
    else:
        read()
