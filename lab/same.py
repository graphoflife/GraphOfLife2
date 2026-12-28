"""Is our copy of the first Graph of Life the same algorithm? Its own program and our engine, side by side.

    python3.12 lab/same.py luck              both get the same luck: every number the old program draws is written down, and ours reads it.
                                             After each step both worlds must have the same agents, tokens and links, and the same readings.
    python3.12 lab/same.py play [workers]    S11: each with its own luck. Plays the worlds that are missing
    python3.12 lab/same.py                   S11: reads them

The old folder is an archive. Its files are copied to a temporary folder first, and nothing is written to it.
"""
import glob, json, math, os, shutil, statistics, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor, as_completed
from again import numbers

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
        for b in birth["decisions"].get("births", []):
            c["births"] += 1
            c["given"] += b["invested"] / b["tokens_before"]
            c["child_links"] += len(b["links"])
            c["handed"] += len(b["handed_over"])
        for f in (birth, game):
            c["starved"] += f["cleanup"]["starved"]
            c["aged"] += f["cleanup"]["aged"]
            c["cut_off"] += f["cleanup"]["orphaned"]
        for w in game["decisions"].get("winners", []):
            c["won"] += w["winner"] != w["node"]
            c["revolts"] += w.get("revolt", 0)
        for a in game["decisions"].get("allocations", []):
            c["spreads"] += a["spread"]
            c["home"] += a["alloc"][0]
            c["staked"] += a["tokens"]
        c["links_cut"] += len(game["decisions"].get("pruned_edges", []))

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

    def note(self, kind, values, of=0):
        """Its kind, how many numbers, out of how many was picked, and the numbers."""
        v = np.ravel(np.asarray(values, dtype=float))
        self.tape.write(struct.pack("<ddd", kind, len(v), of) + v.astype("<f8").tobytes())
        return values

    def random(self, size=None): return self.note(1, self.r.random(size))
    def random_sample(self, size=None): return self.note(1, self.r.random_sample(size))
    def uniform(self, a, b, size): return self.note(2, self.r.uniform(a, b, size=size))
    def normal(self, a, b, size=None): return self.note(3, self.r.normal(a, b, size=size))
    def standard_normal(self, size): return self.note(3, self.r.standard_normal(size))
    def permutation(self, n): return self.note(5, self.r.permutation(n))
    def multinomial(self, n, p): return self.note(6, self.r.multinomial(n, p))

    def randint(self, a, b=None, size=None):
        if b is None:
            return self.note(4, self.r.randint(a), a)
        return self.note(9, self.r.randint(a, b, size=size))

    def choice(self, of, size=None, replace=True, p=None):
        if size is None and p is None:
            # The tape holds which place was drawn.
            return of[self.note(4, int(self.r.randint(len(of))), len(of))]
        if size is None:
            return self.note(4, self.r.choice(of, p=p), of)
        if p is not None:
            return self.note(7, self.r.choice(of, size=size, p=p), of)
        if not replace:
            return self.note(10, self.r.choice(of, size=size, replace=False), len(of))
        return self.note(8, self.r.choice(of, size=size))


REAL = np.random.RandomState


def world(job, taped=False):
    cfg = SimConfig(**{**job["settings"], "total_tokens": job["tokens"], "seed": job["seed"], **job.get("change", {})})
    if taped:
        np.random.RandomState = Taped
        # Between equal rests the old program's sorting leaves the order open when there are more than 16. Here the first comes first.
        sort, np.argsort = np.argsort, lambda a, **_: sort(a, kind="stable")
    return GraphOfLife.new_world(cfg)
'''

LUCK = OLD_SIDE + '''
job = json.loads(sys.argv[1])
real_init = GraphOfLife.GraphOfLife.__init__
def init(self, G, cfg):
    open("links-%s" % sys.argv[2], "w").write("".join(f"{a} {b}\\n" for a, b in G.edges()))
    real_init(self, G, cfg)
GraphOfLife.GraphOfLife.__init__ = init
import gol_strategies  # draws its list of rules, so it comes before the tape
w, life = world(job, taped=True), Life()
if job["hands"] is not None:
    names = list(gol_strategies.GRAMMAR) + list(gol_strategies.MEMORY)
    for i, u in enumerate(sorted(w.brains)):
        w.brains[u] = gol_strategies.brain_for(w.cfg, names[(7 * i + job["hands"]) % len(names)])
for step in range(1, job["steps"] + 1):
    birth, game = w.step(record_decisions=True)
    life.add(birth, game)
    print(json.dumps({"step": step, "tokens": list(zip(game["ids"], game["tokens"])), "links": sorted(sorted(e) for e in game["edges"]), "readings": life.read(game)}))
w.rng.tape.close()
'''

# Settings, tokens, steps. Both baselines, and then every setting of the old program away from where the baselines have it, a few in each world.
SMALL = {"hidden_layers": [16], "message_amount": 4, "random_input_amount": 2}
LINKS = {**SMALL, "valence": 0}
def isles(**k): return {**SMALL, "islands": {"births": "joined", "stakes": "summed", "tokens": "node", "keeps": "nodes", "split": "changed", "mutation": "island", **k}}
TWINS = [("B1", {}, 3000, 12), ("B2", {}, 6000, 130), ("B2", {"valence": 0, "prune_needs": 0}, 3000, 40), ("B2", {"max_age": 9, "birth_links": 1, "prune_needs": 1}, 4000, 60),
         ("B1", {"mend_on_death": True, "message_prepass": False, "hidden_layers": [16], "message_amount": 8}, 3000, 40),
         ("B2", {"allow_handover": True, "message_prepass": True, "mutate_on_replication": False, "keep_home": 0.0, "min_child": 1}, 3000, 40),
         ("B1", {"incumbency": 1.5, "allow_revolutions": False, "hidden_layers": [16], "message_amount": 8}, 3000, 40),
         # brains and what they see
         ("gol-1", {}, 2000, 8), ("B1", {"brain_kind": "binary", **SMALL}, 2000, 40), ("B1", {"brain_kind": "binary", "hidden_layers": [20, 10], "brain_bits": 7, "mutation_sparsity": 0.3}, 2000, 30),
         ("B2", {"brain_kind": "float", "hidden_activation": "tanh", "mutation_numbers": 30, "self_message": "largest"}, 2000, 60),
         ("B2", {"inherited_step": True, "exchange_messages": False, "mutation_probability": 0.8}, 2000, 60), ("B1", {**SMALL, "random_decisions": True}, 2000, 30),
         ("B2", {"mutation_noise_std": 0.0, "mutation_sparsity": 0.3}, 2000, 60),
         # Without random inputs what like neighbours write to each other comes to the same number, and after some 20 to 50 steps the 16th digit decides between them.
         ("B2", {"random_input_amount": 0}, 2000, 40),
         ("B2", {"sense_time": True, "sense_last_game": True, "sense_gifts": True, "allow_gifting": True}, 2000, 60),
         # births
         ("B2", {"mix_at_birth": True, "child_floor": "neighbours", "min_child": 1}, 2000, 80), ("B2", {"mix_at_birth": True, "mix_mates": "parents", "mate_pays": True}, 2000, 80),
         ("B2", {"mix_at_birth": True, "hidden_layers": [12, 8], "brain_kind": "float"}, 2000, 50), ("B2", {"buy_life": True, "max_age": 12}, 2000, 60),
         # tokens
         ("B1", {**SMALL, "allow_gifting": True, "prune_after": "both", "inactive_window": "iteration"}, 2000, 40), ("B1", {**SMALL, "prune_after": "reproduction", "redistribution": "by_tokens"}, 2000, 40),
         ("B1", {**SMALL, "prune_after": "never", "redistribution": "poorest", "tokens_created_per_phase": 20}, 1500, 25), ("B2", {"redistribution": "newborns", "max_age": 15}, 2000, 60),
         ("B2", {"redistribution": "parents", "max_age": 15}, 2000, 60), ("B2", {"redistribution": "children", "max_age": 15}, 2000, 60),
         ("B2", {"redistribution": "local", "max_age": 15}, 2000, 60), ("B1", {**SMALL, "redistribution": "local", "cull": "largest"}, 2000, 40),
         ("B2", {"source": "node", "sink": "agents", "tokens_created_per_phase": 150, "max_age": 20}, 2000, 60), ("B1", {**SMALL, "source": "node", "sink": "agents", "tokens_created_per_phase": 200}, 2000, 40),
         # links
         ("B2", {**LINKS, "link_token": True, "prune_needs": 0}, 4000, 60), ("B1", {**SMALL, "link_token": True, "allow_gifting": True}, 6000, 40),
         ("B2", {**LINKS, "link_search": "jump", "link_token": True}, 4000, 50), ("B2", {"link_search": "walk", "link_consent": "forced"}, 2000, 60),
         ("B2", {"link_search": "reach", "link_steering": "looking"}, 2000, 40), ("B1", {**SMALL, "link_search": "walk", "link_steering": "looking"}, 2000, 30),
         ("B2", {"link_upkeep": "paid_or_used", "link_cut": "either", "prune_needs": 0}, 2000, 60), ("B2", {"link_upkeep": "paid_only", "upkeep_to": "estate", "link_cut": "both", "prune_needs": 0}, 2000, 60),
         # the game
         ("B2", {"contest": "lottery", "allow_revolutions": False}, 2000, 60), ("B2", {"revolt_tokens": "separate", "wealth_guard": "heads"}, 2000, 60),
         ("B2", {"wealth_guard": "limit", "pool": "genotype"}, 2000, 60), ("B2", {"wealth_guard": "level", "pool": "family", "tag_rate": 0.2}, 2000, 60),
         ("B2", {"locks": True}, 2000, 60), ("B1", {**SMALL, "locks": True, "cull": "off", "extinction_threshold": 0}, 2000, 40),
         ("B2", {"allocation": "weakest_first"}, 1000, 25), ("B2", {"allocation": "strongest_first", "revolt_tokens": "separate"}, 1000, 25),
         ("B2", {"allocation": "strongest_first", "contest": "lottery", "allow_revolutions": False, "keep_home": 0.0}, 1000, 20),
         ("B2", {"game": False, "prune_after": "never", "max_age": 20, "prune_needs": 0}, 2000, 60), ("B1", {**SMALL, "game": False, "prune_after": "reproduction", "allow_gifting": True}, 2000, 30),
         ("B1", {**SMALL, "network": "fixed", "prune_after": "never", "n_nodes": 60, "k_neighbors": 6}, 2000, 60),
         # islands
         ("B1", isles(), 2000, 40), ("B1", isles(births="mutant", stakes="alone", keeps="tokens", mutation="node"), 2000, 40),
         ("B1", {**isles(births="always", tokens="island", split="chance", mutation="births"), "wealth_guard": "limit"}, 2000, 40),
         ("B2", {**isles(births="always", tokens="island", stakes="alone", mutation="split"), "mutate_on_replication": False, "mix_at_birth": True}, 2000, 60),
         ("B2", {**isles(births="mutant", tokens="island", split="chance", mutation="split"), "mutate_on_replication": False, "redistribution": "local", "revolt_tokens": "separate"}, 2000, 60)]
# From here on every founder has one of the 200 rules written by hand (engine/src/world/hand.rs) instead of a brain.
BY_HAND = len(TWINS)
MANY = {"n_nodes": 100, "sense_last_game": True}
TWINS += [("B1", MANY, 3000, 60), ("B2", {**MANY, "allow_gifting": True, "link_cut": "either", "prune_needs": 0}, 3000, 100),
          ("B1", {**MANY, **SMALL, "contest": "lottery", "allow_revolutions": False, "allow_gifting": True, "mend_on_death": True}, 3000, 100),
          ("B1", {**MANY, **SMALL, "message_amount": 2, "pool": "genotype", "link_search": "walk", "link_cut": "both"}, 3000, 60),
          ("B2", {**MANY, **SMALL, "allow_handover": True, "mix_at_birth": True, "link_upkeep": "paid_or_used", "prune_needs": 0, "redistribution": "local"}, 3000, 100),
          ("B2", {**MANY, "message_amount": 0, "keep_home": 0.0, "min_child": 1, "link_token": True, "valence": 0, "birth_links": 0}, 4000, 100)]


# What some settings of the old program are called in ours.
OTHER = {"min_child": "least_child", "n_nodes": "founders"}
WORDS = {"reproduction": "births", "blotto": "contest", "true": "on", "false": "off"}


def spell(base, tokens, seed, change):
    """A world in our words, from a baseline and what is changed in the settings of the old program."""
    say = lambda v: WORDS.get(w := "-".join(map(str, v)) if isinstance(v, list) else str(v).lower(), w)
    was, out = {"allow_revolutions": True, "contest": "largest", "mix_mates": "any", "n_nodes": 0, "k_neighbors": 0, "mix_at_birth": False, **settings(base), **change}, {}
    for k, v in change.items():
        if k in ("contest", "allow_revolutions"):
            out["winner"] = "lottery" if was["contest"] == "lottery" else "coalition" if was["allow_revolutions"] else "larger"
        elif k in ("mix_at_birth", "mix_mates"):
            out["two_parents"] = was["mix_mates"] if was["mix_at_birth"] else "no"
        elif k == "game":
            out |= {} if v else {"contested": "nothing", "round": "births_only"}
        elif k == "link_token":
            out["link_cost"] = "held" if v else "nothing"
        elif k == "rewire_p":
            out["ring_moved"] = f"{100 * v:g}"
        elif k == "islands":
            out |= {"islands": "on", **{f"islands_{x}": y for x, y in v.items()}}
        elif k != "k_neighbors":
            out[OTHER.get(k, k)] = say(v)
        # What an agent keeps at home it also keeps when it has a child.
        if k == "keep_home":
            out["parent_keeps"] = "on" if v else "off"
    # The old program gives larger worlds more links at the start, unless it is told how many.
    founders = was["n_nodes"] or tokens // 100
    out["ring_links"] = str((was["k_neighbors"] or max(founders // 100, 5)) & ~1)
    return ",".join([base, f"total_tokens={tokens}", f"seed={seed}", *(f"{k}={v}" for k, v in out.items())])


def settings(base):
    if base == "gol-1":
        return {}
    return json.load(open(f"{OLD}/book/experiments/{base}.json"))["settings"]


def copy_old(folder, script):
    for path in glob.glob(f"{OLD}/*.py"):
        shutil.copy(path, folder)
    with open(f"{folder}/one.py", "w") as f:
        f.write(script)
    return {**os.environ, "OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1", "PYTHONDONTWRITEBYTECODE": "1"}


def luck(workers=4, only=None):
    begun = time.time()
    with tempfile.TemporaryDirectory() as folder:
        quiet = copy_old(folder, LUCK)

        def one(k):
            base, change, tokens, steps = TWINS[k]
            hands = k if k >= BY_HAND else None
            job = {"hands": hands, "settings": settings(base), "tokens": tokens, "seed": 100 + k, "steps": steps, "change": change}
            run = lambda *a: subprocess.run(["nice", "-n", "19", *a], cwd=folder, env=quiet, capture_output=True, text=True)
            old = run(sys.executable, "one.py", json.dumps(job), str(k))
            new = run(GOL2, "first-tape", spell(base, tokens, 100 + k, change), str(steps), f"links-{k}", f"tape-{k}", *([str(hands)] if hands is not None else []))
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
        print(f"{wrong} of {len(only or TWINS)} worlds differ, {time.time() - begun:.0f} s")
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
            return {"program": program, "base": base, "address": numbers([spell(base, TOKENS, seed, {})])[0], "seed": seed, "end": lines[-1]["end"], "steps": lines[-1]["step"], "seconds": lines[-1]["seconds"], "looks": lines[:-1]}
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
        luck(int(os.environ.get("WORKERS", 4)), [int(x) for x in sys.argv[2:]])
    elif "play" in sys.argv:
        play(int(sys.argv[2]) if len(sys.argv) > 2 else 4)
    else:
        read()
