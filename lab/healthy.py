"""M6: healthy and diverse worlds among all settings.

    python3.12 lab/healthy.py choose           draws the worlds and writes them to notebook/data/healthy-chosen.json. Done once
    python3.12 lab/healthy.py play [workers]   plays them, one line for each world in notebook/data/healthy.jsonl
    python3.12 lab/healthy.py                  reads what there is

The lines for "healthy" are those of lab/variety.py, unchanged. Two more were set here before anything was played: a world has no giant
if its richest agent holds at most 2% of all tokens, and it is awake if at least 1 agent in 1,000 has a child in each step.
"""
import collections, json, os, random, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
from variety import alive, missed

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2 = os.environ.get("GOL2", f"{HERE}/engine/target/release/gol2")
CHOSEN, STORE = (f"{HERE}/notebook/data/healthy{x}" for x in ("-chosen.json", ".jsonl"))
TOKENS, STEPS, SEED, DRAWN, PATIENCE = 16384, 2048, 901, 400, 1800
SIZE = f"total_tokens={TOKENS},seed={SEED}"
STARTS = {"beside B2": "B2", "beside the flow world": "C4w7F3P2-B0H4-X3-L0K0-M3-R0f32"}
SMALL = "B1,hidden_layers=16,message_amount=8,message_prepass=off"
# The six questions with a large answer, that brings many settings of its own.
LARGE = {"contested": "shares", "births": "shares", "deaths": "estate", "links": "lapse", "minds": "brain", "round": "births_first"}
PARTS = tuple(LARGE)
# The values that are tried where a setting takes any number, and what has to change together with others.
NUMBERS = {
    "birth_links": (0, 1, 2, 3, 5), "least_child": (0, 1, 5, 10, 20), "valence": (0, 4, 6, 8, 16), "prune_needs": (0, 1, 2), "keep_home": (0, 0.1, 0.3, 0.5), "incumbency": (1, 1.5, 2), "max_age": (0, 20, 50, 100, 300),
    "message_amount": (2, 8, 16), "random_input_amount": (0, 5), "mutation_probability": (0.05, 0.2, 0.5, 1), "mutation_sparsity": (0.01, 0.1, 0.3),
    "mutation_noise_std": (0.05, 0.2, 0.4), "hidden_layers": ("8", "16", "32", "16-16"),
    "mistakes": (63, 2, 4, 6), "founders": ("1:4", "1:100", 32, 256), "ring_links": (2, 4, 10), "ring_moved": (0, 20, 100), "wear": (4, 5, 6, 7), "springs": (0, 8, 64), "trades": (0, 6, 63), "catch_minds": (0, 3),
    "living_minds": (0, 8), "die_by_chance": (0, 7), "game_of_moves": (0, 8, 20),
}
TOGETHER = {
    "mate_pays=on": "two_parents=any", "buy_life=on": "max_age=100", "link_steering=looking": "link_search=walk", "link_consent=forced": "link_search=walk", "ring_moved=20": "ring_links=4", "ring_moved=100": "ring_links=4",
    "upkeep_to=estate": "link_upkeep=paid_or_used", "sense_gifts=on": "allow_gifting=on", "message_prepass=on": "exchange_messages=on", "exchange_messages=off": "message_prepass=off", "pool=family": "tag_rate=0.05",
    "revolt_tokens=separate": "winner=coalition", "wealth_guard=heads": "winner=coalition", "islands=on": "mutate_on_replication=off", "births=shares": "allow_handover=off", "minds=brain": "hidden_layers=16,message_amount=8,message_prepass=off",
}
# Not drawn: what adds or takes tokens, switches the game or the network off, ignores brains, plays token by token, or is a trial of a single experiment.
LEFT_OUT = {"seed", "total_tokens", "tokens_created_per_phase", "source", "sink", "network", "random_decisions", "allocation", "extinction_threshold", "trial", "strangers_meet", "crumbs", "rival", "tag_rate",
            "brain_bits", "mutation_numbers", "islands_births", "islands_stakes", "islands_tokens", "islands_keeps", "islands_split", "islands_mutation"}


def name(text):
    """The one name of a world, or nothing if the engine refuses it."""
    out = subprocess.run([GOL2, "name", text], capture_output=True, text=True)
    return out.stdout.strip() if out.returncode == 0 else None


def options():
    known = [json.loads(l) for l in subprocess.run([GOL2, "all-settings"], capture_output=True, text=True, check=True).stdout.splitlines()]
    out = {}
    for s in known:
        values = s["words"] or NUMBERS.get(s["name"], ())
        if s["name"] not in LEFT_OUT and values:
            out[s["name"]] = [str(v) for v in values]
    return out


def changed(world, setting, value):
    more = TOGETHER.get(f"{setting}={value}")
    return name(f"{world};{setting}={value}" + f",{more}" * bool(more))


def told(address):
    """Every setting of a world: its value, whether it matters there, whether it is unusual, and how it stands in the number."""
    return json.loads(subprocess.run([GOL2, "settings", address], capture_output=True, text=True, check=True).stdout)["is"]


def parts(address):
    """The answers to the six large questions."""
    is_ = told(address)
    return {p: is_[p][0] for p in PARTS}


def draw(luck, all_options):
    """One world by chance. Each of the six large questions gets its large answer with even chances, else one of the others, and one other setting in three is drawn anew.
    A setting that would change one of these answers is not taken."""
    world = name(f"{luck.choice(['B2', SMALL])};{SIZE}")
    want = {}
    for part in PARTS:
        want[part] = luck.choice([v for v in all_options[part] if v != LARGE[part]]) if luck.random() < 0.5 else LARGE[part]
    # All six at once, since some only go together. What the engine refuses is drawn again.
    more = [TOGETHER["births=shares"]] * (want["minds"] != "brain" and want["births"] == "shares")
    world = name(f"{world};" + ",".join([f"{k}={v}" for k, v in want.items()] + more))
    if not world:
        return draw(luck, all_options)
    fixed = parts(world)
    for setting in luck.sample([s for s in all_options if s not in PARTS], len(all_options) - len(PARTS)):
        if luck.random() < 1 / 3:
            now = changed(world, setting, luck.choice(all_options[setting]))
            if now and parts(now) == fixed:
                world = now
    return world


def choose():
    luck, every, chosen = random.Random(27), options(), {}
    drawn = {}
    while len(drawn) < DRAWN:
        drawn[draw(luck, every)] = 1
    chosen["drawn by chance"] = list(drawn)
    for group, start in STARTS.items():
        base = name(f"{start};{SIZE}")
        chosen[group] = list(dict.fromkeys([base] + [w for s, values in every.items() for v in values if (w := changed(base, s, v))]))
    with open(CHOSEN, "w") as f:
        json.dump(chosen, f, indent=0)
    print({k: len(v) for k, v in chosen.items()})


def jobs():
    chosen = json.load(open(CHOSEN))
    # Turn by turn from all groups, so that every group is read early.
    lists, seen = [iter(v) for v in chosen.values()], set()
    order = [w for k in range(max(map(len, chosen.values()))) for v in chosen.values() if k < len(v) for w in [v[k]]]
    return [(w, STEPS) for w in dict.fromkeys(order)]


def rows():
    return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def play(workers, todo=None):
    have, lock = {(r["address"], r["steps"]) for r in rows()}, threading.Lock()
    todo = [j for j in todo or jobs() if j not in have]
    print(len(todo), "worlds to play", flush=True)

    def one(job):
        address, steps = job
        line = {"address": address, "steps": steps}
        try:
            out = subprocess.run(["nice", "-n", "19", GOL2, "run", address, str(steps)], capture_output=True, text=True, timeout=PATIENCE)
            if out.returncode:
                print(job, out.stderr[-600:], file=sys.stderr, flush=True)
                return
            *looks, end = [json.loads(x) for x in out.stdout.splitlines()]
            line |= {"end": end["end"], "step": end["step"], "seconds": end["seconds"], "readings": looks[-1]["readings"] if looks else {},
                     "before": {x["step"]: missed(x["readings"]) for x in looks[:-1] if x["step"] >= 256}}
        except subprocess.TimeoutExpired:
            line |= {"end": "too slow", "step": None, "seconds": PATIENCE, "readings": {}}
        with lock, open(STORE, "a") as f:
            f.write(json.dumps(line) + "\n")

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, todo))


# ------------------------------------------------------------------ reading
def reads(row):
    """What a world misses. A world that died in the end has nothing."""
    return missed(row["readings"]) if row["end"] not in ("dead", "too slow") else ["alive"]


def good(row):
    """Healthy, without a giant and awake."""
    r = row["readings"]
    return not reads(row) and r["richest"] <= 0.02 and r["births"] >= 0.001


def mixed(address):
    """Whether some of the six questions have their large answer in this world, and some a small one."""
    is_ = parts(address)
    return len({is_[p] == LARGE[p] for p in PARTS}) == 2


def table(some):
    print("  lives   gini  richest   hub  links  room/twin  dimension  births  agents   misses / world")
    for row in some:
        r = row["readings"]
        print(f"{r['life_kinds']:7.1f}  {r['gini']:5.2f}  {r['richest']:7.4f} {r['top_hub']:5.3f}  {2 * r['links_per_agent']:5.1f}  {r['distance'] / (r.get('twin.distance') or 1e9):9.2f}  {r['dimension']:9.2f}  {r['births']:6.4f}  {r['agents']:6.0f}   "
              f"{', '.join(reads(row)) or ('GOOD' if good(row) else 'HEALTHY')} / {row['address'].replace(',' + SIZE, '')}")


def read():
    seen, every = {(r["address"], r["steps"]): r for r in rows()}, []
    for group, worlds in json.load(open(CHOSEN)).items():
        have = [seen[w, STEPS] for w in worlds if (w, STEPS) in seen]
        living = [r for r in have if reads(r) != ["alive"]]
        slow = sum(r["end"] == "too slow" for r in have)
        lost = collections.Counter(x for r in living for x in reads(r))
        print(f"\n{group}: {len(have)} of {len(worlds)} played, {slow} too slow, {len(living)} live; healthy: {sum(not reads(r) for r in living)}, without a giant and awake: {sum(map(good, living))}")
        if living:
            print("   lines missed by the living: " + ", ".join(f"{k} {n / len(living):.0%}" for k, n in lost.most_common()))
            print(f"   kinds of lives: the middle world {statistics.median(r['readings']['life_kinds'] for r in living):.1f}, the most {max(r['readings']['life_kinds'] for r in living):.1f}")
        every += living
    for title, some in (("healthy", [r for r in every if not reads(r)]), ("one line missed", [r for r in every if len(reads(r)) == 1])):
        some = sorted({r["address"]: r for r in some}.values(), key=lambda r: -r["readings"]["life_kinds"])
        print(f"\n{title}: {len(some)} worlds, {sum(mixed(r['address']) for r in some)} of them with some large answers and some small ones")
        table(some[:20])


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": play(int(sys.argv[2]) if len(sys.argv) > 2 else 4)
    else: {"choose": choose, "read": read}[what]()
