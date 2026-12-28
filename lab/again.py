"""N7 and B5: the experiments of the first Graph of Life once more, with its own algorithm (engine/src/world) and its own recipes.

    python3.12 lab/again.py play [workers]   plays what is missing, one large world beside the others
    python3.12 lab/again.py                  reads what there is

Our first try (N1 to N6, P2, B3, B4) used laws that are only like the first project's. One line for each world goes to notebook/data/again.jsonl.
"""
import json, os, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
from first import power, ranks

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2 = os.environ.get("GOL2", f"{HERE}/engine/target/release/gol2")
STORE = f"{HERE}/notebook/data/again.jsonl"

# The recipes are those of the first project's book (book/experiments), under our names of its settings. It gave a founder of a large world more links on the ring: one for every hundred founders, and at least 4.
SIMPLEST = "exchange_messages=off,message_prepass=off,allow_handover=off,winner=larger,mutate_on_replication=on"
SMALL = "hidden_layers=16-16-16,hidden_activation=tanh"
LONG = ("message_amount=4,random_input_amount=2,message_prepass=off,hidden_activation=tanh,hidden_layers=50-50-50-50-50,allow_handover=off,mutate_on_replication=on,"
        "mend_on_death=on,redistribution=children,link_search=walk,link_consent=forced,link_cost=held")
APART = {
    "B1": (10000, "cull=off"),
    "3026": (30000, "hidden_layers=50-50-50,hidden_activation=tanh,message_amount=16,random_input_amount=0,winner=larger,redistribution=local,mutate_on_replication=on,"
                    "mend_on_death=on,valence=16,mutation_noise_std=0.4,cull=off,founders=150"),
    "3004": (30000, "hidden_layers=16-16-16-16,hidden_activation=tanh,message_prepass=off,allow_handover=off,winner=lottery,allow_gifting=on,mutate_on_replication=on,"
                    "mend_on_death=on,link_cost=held,mutation_probability=0.1,cull=off,redistribution=local,founders=150"),
    "3080": (30000, "hidden_layers=16-16-16-16-16,hidden_activation=tanh,message_amount=4,random_input_amount=0,allow_gifting=on,redistribution=local,mend_on_death=on,valence=16,link_cost=held,"
                    "link_search=jump,mutation_probability=0.4,mutation_noise_std=0.4,cull=off"),
}
WHOLE = {"all the rules": "", "without mending": "mend_on_death=off", "every unused link ends": "prune_needs=0", "no links at birth": "birth_links=0", "no limit on links": "valence=0", "links handed over": "allow_handover=on"}
POOR = {"all the rules": "", "only the last token kept": "keep_home=0.01", "nothing kept": "keep_home=0,parent_keeps=off", "half kept": "keep_home=0.5", "children of any size": "least_child=1", "no old age": "max_age=0"}
CHANGED = {"as it is": "", "a raffle": "winner=lottery", "no coalitions": "winner=larger", "no messages": "exchange_messages=off,message_prepass=off",
           "no links handed over": "allow_handover=off", "neighbours of the dead join hands": "mend_on_death=on", "tokens of the dead stay near": "redistribution=local",
           "local rules only": "cull=off,mend_on_death=on,redistribution=local", "links cost tokens": "link_cost=held"}
SIZES, LIVES, TWO = (3200, 12800, 51200, 204800), (2500, 5000, 10000, 20000, 40000), (12800, 51200)
KEEP = ("agents links links_per_agent top_hub clustering in_core distance dimension clump_links twin.clump_links twin.dimension twin.clustering life.size life.single life.alone life.pieces "
        "life.largest_piece life.births life.starved life.aged life.cut_off life.won life.gini life.richest life.age life.kinds life.commonest").split()


def numbers(texts):
    """The numbers of many worlds that are written in words."""
    out = subprocess.run([GOL2, "names"], input="\n".join(texts), capture_output=True, text=True, check=True).stdout.split("\n")[:len(texts)]
    assert not [x for x in out if x.startswith("no world")], out
    return out


def jobs():
    """The jobs with the number of each world."""
    all_jobs = list(recipes())
    return [(*j[:3], n, *j[4:]) for j, n in zip(all_jobs, numbers([j[3] for j in all_jobs]))]


def recipes():
    """Which question, which kind, tokens, address, steps, how often it is read. The short questions come first."""
    def many(part, kind, base, tokens, change, seeds, steps, every):
        for s in seeds:
            yield part, kind, tokens, ",".join(x for x in (base, change, f"total_tokens={tokens}", f"seed={s}") if x), steps, every
    for kind, change in POOR.items():
        yield from many("poor", kind, "B2", 10000, change, range(401, 417), 1000, 50)
    for kind, change in WHOLE.items():
        yield from many("whole", kind, "B2", 5000, change, range(401, 417), 1000, 50)
    for brain, more in (("large brain", ""), ("small brain", "," + SMALL)):
        for who, contest in (("highest bidder", ""), ("raffle", ",winner=lottery")):
            yield from many("bidder", f"{who}, {brain}", "B1", 10000, SIMPLEST + more + contest, range(401, 413), 3000, 100)
    for kind, change in (("by chance", "random_decisions=on"), ("minds that change", ""), ("minds that never do", "mutation_sparsity=0")):
        yield from many("minds", kind, "B1", 10000, change, range(401, 425), 3000, 100)
    for tokens in LIVES:
        yield from many("lives", tokens, "B1", tokens, f"{LONG},founders={tokens // 50}" + ",ring_links=8" * (tokens == 40000), range(401, 409), 3000, 100)
    for kind, (tokens, change) in APART.items():
        yield from many("apart", kind, "B1", tokens, change, range(401, 407 if kind == "B1" else 405), 1000, 100)
    for tokens in SIZES:
        yield from many("sizes", "as it is", "B1", tokens, "ring_links=20" * (tokens == 204800), range(401, 407), 600, 50)
    for tokens in TWO:
        for kind, change in CHANGED.items():
            if change:
                yield from many("rules", kind, "B1", tokens, change, range(401, 407), 600, 50)


def rows():
    return [json.loads(l) for l in open(STORE)] if os.path.exists(STORE) else []


def play(workers):
    have, lock = {r["address"] for r in rows()}, threading.Lock()
    todo = [j for j in jobs() if j[3] not in have]
    print(len(todo), "worlds to play", flush=True)

    def one(job):
        part, kind, tokens, address, steps, every = job
        out = subprocess.run(["nice", "-n", "19", GOL2, "first", address, str(steps), str(every)], capture_output=True, text=True)
        if out.returncode:
            print(job, out.stderr[-600:], file=sys.stderr, flush=True)
            return
        *looks, end = [json.loads(x) for x in out.stdout.splitlines()]
        line = {"part": part, "kind": kind, "tokens": tokens, "address": address, "end": end["end"], "steps": end["step"], "seconds": end["seconds"],
                "looks": [{"step": x["step"], **{k: x["readings"][k] for k in KEEP if k in x["readings"]}} for x in looks]}
        with lock, open(STORE, "a") as f:
            f.write(json.dumps(line) + "\n")

    # A world of 204,800 tokens needs over 2 GB, so there is never more than one of them.
    with ThreadPoolExecutor(1) as large, ThreadPoolExecutor(max(workers - 1, 1)) as small:
        for j in todo:
            (large if j[2] > 100000 else small).submit(one, j)



# ------------------------------------------------------------------ reading
def middle(world, key, since):
    """The mean of a reading over the looks after this step."""
    v = [x[key] for x in world["looks"] if x["step"] > since and key in x]
    return sum(v) / len(v) if v else None


def groups(part):
    want, seen = {}, {r["address"]: r for r in rows()}
    for j in jobs():
        if j[0] == part:
            want.setdefault((j[1], j[2]), []).append(seen.get(j[3]))
    return {k: ([w for w in v if w], len(v)) for k, v in want.items()}


def played(part):
    """The same, or nothing if no world of this question is done."""
    g = groups(part)
    return g if any(v[0] for v in g.values()) else None


def lives(worlds):
    return [w for w in worlds if w["end"] == "asked"]


def mid(worlds, key, since):
    v = [x for w in worlds if (x := middle(w, key, since)) is not None]
    return statistics.median(v) if v else float("nan")


def spread(v):
    return statistics.stdev(v) / statistics.mean(v) if len(v) > 1 else float("nan")


def breaks(w):
    """Which marks of a network that cannot break this world misses, from step 200 on."""
    if w["end"] == "dead":
        return ["dead"]
    late = [x for x in w["looks"] if x["step"] > 200]
    marks = {"agents cut off": sum(x["life.cut_off"] for x in late) > 0, "loops": statistics.median(x["in_core"] for x in late) < 0.8,
             "hub": statistics.median(x["top_hub"] for x in late) > 0.05, "links": not 1.5 <= statistics.median(x["links_per_agent"] for x in late) <= 6}
    return [k for k, v in marks.items() if v]


def tilt(worlds):
    """Clumping over that of the random twin, the mean of the last three looks."""
    late = [x["clump_links"] / x["twin.clump_links"] for x in worlds["looks"][-3:] if x.get("clump_links") and x.get("twin.clump_links")]
    return sum(late) / len(late) if late else 0.0


def read():
    head = lambda text: print("\n" + text)
    if g := played("sizes"):
        head("a. Size and shape of B1, steps 500 to 600, middle worlds\n   tokens   worlds  agents (fewest, most)       agents per token  links per agent  in loops  clustering  inequality")
        x, agents, links = [], [], []
        for (_, t), (v, n) in g.items():
            if not (v := lives(v)):
                continue
            size = [middle(w, "life.size", 500) for w in v]
            x += [t] * len(v); agents += size; links += [middle(w, "links", 500) for w in v]
            print(f"{t:>9,}  {len(v)} of {n}  {statistics.median(size):8,.0f} ({min(size):,.0f}, {max(size):,.0f})   {statistics.median(size) / t:15.3f}  {mid(v, 'links_per_agent', 500):13.2f}  {mid(v, 'in_core', 500):9.2f}  {mid(v, 'clustering', 500):9.3f}  {mid(v, 'life.gini', 500):9.2f}")
        if len(set(x)) > 1:
            print(f"agents grow with exponent {power(x, agents):.2f}, links with {power(x, links):.2f}")
    if g := played("minds"):
        head("b. Do minds matter? B1, 10,000 tokens, steps 500 to 3,000\n                       live      agents   spread of agents   spread of births   lived")
        for (kind, _), (v, n) in g.items():
            alive = lives(v)
            print(f"{kind:<20} {len(alive):>2} of {len(v)}/{n}  {mid(alive, 'life.size', 500):6,.0f}  {spread([middle(w, 'life.size', 500) for w in alive]):12.2f}  {spread([middle(w, 'life.births', 500) for w in alive]):15.2f}       {statistics.median([w['steps'] for w in v] or [0]):,.0f}")
    if g := played("bidder"):
        head("c. The highest bidder or a raffle? The simplest world, 10,000 tokens, 3,000 steps")
        for (kind, _), (v, n) in g.items():
            print(f"{kind:<30} {len(v) - len(lives(v)):>2} of {len(v)}/{n} died   agents {mid(lives(v), 'life.size', 500):6,.0f}   richest holds {mid(lives(v), 'life.richest', 2000):.3f}   inequality {mid(lives(v), 'life.gini', 2000):.2f}")
    if g := played("apart"):
        head("d. Pieces that break off live on, 1,000 steps, the last look")
        for (kind, t), (v, n) in g.items():
            last = [w["looks"][-1] for w in v]
            if last:
                m = lambda k: statistics.median(x[k] for x in last)
                print(f"{kind:<6} {t:>7,} tokens  {len(v)}/{n}   agents {m('agents'):7,.0f}   largest piece {m('life.largest_piece'):.4f} (most {max(x['life.largest_piece'] for x in last):.4f})   alone {m('life.alone'):.2f}   under 1%: {sum(x['life.largest_piece'] < 0.01 for x in last)}")
    if g := played("lives"):
        head("e. Do larger worlds live longer? The rules of G-E46, 3,000 steps")
        t, life = [], []
        for (_, tokens), (v, n) in g.items():
            t += [tokens] * len(v); life += [w["steps"] for w in v]
            print(f"{tokens:>7,} tokens  {len(lives(v))} of {len(v)}/{n} live   steps lived: {sorted(w['steps'] for w in v)}")
        if len(set(t)) > 1 and len(set(life)) > 1:
            print(f"rank correlation of tokens and life {statistics.correlation(ranks(t), ranks(life)):.2f}")
    if g := played("whole"):
        head("f. A network that cannot break: B2, 5,000 tokens, steps 200 to 1,000\n                          worlds that miss a mark     what they miss       agents  links per agent  in loops  dimension  cut off a step")
        for (kind, _), (v, n) in g.items():
            missed = [breaks(w) for w in v]
            what = ", ".join(f"{k} {sum(k in m for m in missed)}" for k in ("dead", "agents cut off", "loops", "hub", "links") if any(k in m for m in missed))
            print(f"{kind:<24} {sum(map(bool, missed)):>2} of {len(v)}/{n}   {what:<40} {mid(lives(v), 'life.size', 200):6,.0f}  {mid(lives(v), 'links_per_agent', 200):8.2f}  {mid(lives(v), 'in_core', 200):8.2f}  {mid(lives(v), 'dimension', 200):8.2f}   {mid(lives(v), 'life.cut_off', 200):.5f}")
    if g := played("poor"):
        head("g. Who holds a single token? B2, 10,000 tokens, steps 300 to 1,000")
        for (kind, _), (v, n) in g.items():
            print(f"{kind:<26} {len(lives(v)):>2} of {len(v)}/{n} live   a single token {mid(lives(v), 'life.single', 300):.2f}   agents {mid(lives(v), 'life.size', 300):6,.0f}   last death at step {max([w['steps'] for w in v if w['end'] == 'dead'], default=0)}")
    base = groups("sizes")
    if g := played("rules"):
        head("B5. Clumping over that of the random twin, steps 500 to 600: middle of the worlds (0 for one that died)\n                                    12,800 (live)     51,200 (live)    rise   links per agent, in loops, agents at 51,200")
        for kind in CHANGED:
            v = [(base if kind == "as it is" else g)[(kind, t)][0] for t in TWO]
            if all(v):
                a, b = (statistics.median(tilt(w) if w["end"] == "asked" else 0.0 for w in x) for x in v)
                print(f"{kind:<34} {a:6.2f} ({len(lives(v[0]))} of {len(v[0])})   {b:6.2f} ({len(lives(v[1]))} of {len(v[1])})   {b / a if a else float('nan'):5.2f}   {mid(lives(v[1]), 'links_per_agent', 500):5.2f}  {mid(lives(v[1]), 'in_core', 500):5.2f}  {mid(lives(v[1]), 'life.size', 500):7,.0f}")


if __name__ == "__main__":
    if "play" in sys.argv:
        play(int(sys.argv[2]) if len(sys.argv) > 2 else 4)
    else:
        read()
