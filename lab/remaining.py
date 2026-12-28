"""U7: the questions of the branches G, J, K, L and T, asked of one shared set of worlds drawn by chance from all settings.

    python3.12 lab/remaining.py choose           draws the worlds and writes them to notebook/data/fresh-remaining-chosen.json. Done once
    python3.12 lab/remaining.py play [workers]   plays them, four lines for each world in notebook/data/fresh-remaining.jsonl
    python3.12 lab/remaining.py                  reads what there is
    python3.12 lab/remaining.py three            plays the one world with a core of three dimensions again, with six new seeds

J: `deal` and `leave`: is the structure made again after the links were dealt out? G: `groups`: do dense groups outlive their members?
L and T: `net`: the last network, merged again and again (lab/merge.py), and the number of dimensions of its core (lab/space.py).
K needs no new world: it reads the living worlds of U3 and U4, with 4,096 and 16,384 tokens. The marks are those of the old branches.
"""
import collections, json, os, random, resource, statistics, subprocess, sys, threading, time
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor, as_completed
import numpy as np
import bigger, cores, critical, deal, fresh, groups, healthy, knots, merge, shared, space

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-remaining{x}" for x in ("-chosen.json", ".jsonl"))
WORLDS, STEPS, WATCHED, PATIENCE = 120, 1024, 512, 3600
WHAT = ("net", "deal", "leave", "groups")
KEPT = ("agents", "links_per_agent", "births")


def living():
    """The living worlds of the shared draw that also live with 16,384 tokens."""
    seen = {r["address"]: r for r in fresh.rows(bigger.STORE)}
    return [(r, big) for r in bigger.living() if (big := seen.get(bigger.sized(r["address"], bigger.LARGE))) and fresh.alive(big)]


def choose():
    some = sorted(big["address"] for _, big in living())
    json.dump(random.Random(1007).sample(some, WORLDS), open(CHOSEN, "w"), indent=0)
    print(WORLDS, "drawn from", len(some))


def jobs():
    return [(a, what) for a in json.load(open(CHOSEN)) for what in WHAT] if os.path.exists(CHOSEN) else []


def bounded():
    resource.setrlimit(resource.RLIMIT_AS, (3 << 29, 3 << 29))


def one(job):
    address, what = job
    start, line = time.time(), {"address": address, "what": what}
    asks = {"net": ["links", address, STEPS], "groups": ["groups", address, STEPS, STEPS + WATCHED, 1, 2]}.get(what, [what, address, STEPS])
    try:
        out = subprocess.run(["nice", "-n", "19", healthy.GOL2, *map(str, asks)], capture_output=True, text=True, timeout=PATIENCE, preexec_fn=bounded)
        if out.returncode:
            return line | {"stopped": out.stderr[-200:], "seconds": time.time() - start}
        if what == "net": line |= network(out.stdout)
        elif what == "groups": line["readings"] = json.loads(out.stdout.splitlines()[-1])["readings"]
        else:
            line["looks"] = {}
            for look in map(json.loads, out.stdout.splitlines()):
                r = look["readings"]
                line["looks"][str(look["after"])] = {k: r.get(k, 0) for k in KEPT} | {"clumping": r["clump_links"] / r["twin.clump_links"] if r.get("twin.clump_links") else 0}
    except subprocess.TimeoutExpired:
        line["stopped"] = "too slow"
    return line | {"seconds": round(time.time() - start, 1)}


def network(text):
    edges = [tuple(map(int, l.split())) for l in text.splitlines()]
    if not edges: return {"stopped": "no links"}
    largest = lambda near: {i: near[i] for i in max(knots.parts(near, near), key=len)}
    own, twin = largest(knots.net(edges)), largest(knots.net(knots.dealt(edges, 1)))
    return {"levels": merge.levels(own, 1), "twin": merge.levels(twin, 1), "core": json.loads(json.dumps(space.read_core(np.array(edges, dtype=np.int64)), default=float))}


def play(workers):
    have = {(r["address"], r["what"]) for r in fresh.rows(STORE)}
    todo = [j for j in jobs() if j not in have]
    print(len(todo), "to play", flush=True)
    with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
        for done in as_completed([pool.submit(one, j) for j in todo]):
            f.write(json.dumps(done.result()) + "\n")
            f.flush()


def read():
    rows = {(r["address"], r["what"]): r for r in fresh.rows(STORE)}
    print(f"{len(rows)} of {len(jobs())} parts are played, {sum(r['seconds'] for r in rows.values()) / 3600:.1f} hours; stopped: {dict(collections.Counter(r['what'] for r in rows.values() if 'stopped' in r))}")
    of = lambda what: {a: rows[a, what] for a in json.load(open(CHOSEN)) if (a, what) in rows and "stopped" not in rows[a, what]}
    # J
    dealt, left = of("deal"), of("leave")
    both = [a for a in dealt if a in left]
    share = {a: (deal.share(dealt[a]["looks"], STEPS), deal.share(left[a]["looks"], STEPS)) for a in both}
    share = {a: v for a, v in share.items() if v[0] is not None}
    print(f"\nJ. {len(both)} worlds were dealt out; {len(share)} clump enough over their twin to ask, {sum(v[1] >= 0.5 for v in share.values())} of them keep at least half of it when left alone")
    kept = {a: v for a, v in share.items() if v[1] >= 0.5}
    print(f"   of these it comes back (half or more) in {sum(v[0] >= 0.5 for v in kept.values())}, and is left over (less than a quarter) in {sum(v[0] < 0.25 for v in kept.values())}")
    if kept: print(f"   the middle share that comes back: {statistics.median(v[0] for v in kept.values()):.2f}")
    fights = {a: healthy.parts(a)["contested"] not in ("nothing", "food") for a in kept}
    awake = {a: left[a]["looks"][max(left[a]["looks"], key=int)]["births"] >= 0.001 for a in kept}
    for title, some in (("with fights", [a for a in kept if fights[a]]), ("without fights", [a for a in kept if not fights[a]]), ("awake", [a for a in kept if awake[a]]), ("still", [a for a in kept if not awake[a]])):
        print(f"   {title}: comes back in {sum(kept[a][0] >= 0.5 for a in some)} of {len(some)}, left over in {sum(kept[a][0] < 0.25 for a in some)}")
    # G
    seen = {a: r["readings"] for a, r in of("groups").items()}
    asked = {a: r for a, r in seen.items() if r["agents"] >= 8 and r["replaced"] >= groups.REPLACED}
    some = {a: r for a, r in asked.items() if r["groups"] >= 1}
    last = [a for a, r in some.items() if r["outlived"] >= groups.ENOUGH and r["twin_groups"] * 2 < r["groups"]]
    print(f"\nG. {len(seen)} worlds were followed; in {len(asked)} half of the agents were replaced; {len(some)} of these have dense groups, {sum(r['twin_groups'] * 2 < r['groups'] for r in some.values())} more than twice as many as by chance\n   groups that outlive their members: {len(last)}", *last)
    # L
    nets = of("net")
    drifts = [(a, merge.drift(r["levels"]), merge.drift(r["twin"])) for a, r in nets.items()]
    drifts = [d for d in drifts if d[1] == d[1] and d[2] == d[2]]
    print(f"\nL. {len(nets)} networks were merged, {len(drifts)} are large enough. Looks the same: {sum(abs(d[1]) <= merge.SAME for d in drifts)}; drifts at least {merge.OTHER} less than its twin: {sum(d[2] - d[1] >= merge.OTHER for d in drifts)}")
    if drifts: print(f"   the middle drift {statistics.median(d[1] for d in drifts):.2f}, of the twins {statistics.median(d[2] for d in drifts):.2f}")
    # A tree stays a tree when it is merged, so it says little that it looks the same.
    once = {a: nets[a]["levels"][1][1] for a, *_ in drifts}
    for title, some in (("trees after one merging (at most 1.05 links for each agent)", [d for d in drifts if once[d[0]] <= 1.05]), ("nearly trees (at most 1.25)", [d for d in drifts if 1.05 < once[d[0]] <= 1.25]), ("all others", [d for d in drifts if once[d[0]] > 1.25])):
        print(f"   {title}: {len(some)}, look the same {sum(abs(d[1]) <= merge.SAME for d in some)}, twins that do {sum(abs(d[2]) <= merge.SAME for d in some)}")
    # T
    inner = {a: r["core"] for a, r in nets.items() if r["core"]["agents"] >= 300}
    print(f"\nT. {len(inner)} networks have a core of 300 agents or more. Of so many dimensions, and holding when torn:", ", ".join(f"{d}: {sum(cores.is_core(r, d) for r in inner.values())}" for d in (1, 2, 3, 4)))
    if inner: cores.table(sorted(inner.items(), key=lambda x: cores.off(x[1]))[:6])
    # K
    two = [(a["readings"], b["readings"], b["address"]) for a, b in living()]
    typical = [(a["piece_typical"], b["piece_typical"], n) for a, b, n in two if a.get("piece_typical") and b.get("piece_typical")]
    grow = [n for a, b, n in typical if b >= critical.WIDER * a]
    far = [(critical.ratio(a), critical.ratio(b), n) for a, b, n in two if a.get("twin.clump_far") and b.get("twin.clump_far")]
    on = {n for a, b, n in far if b >= critical.ON * a and b >= 2}
    print(f"\nK. {len(two)} worlds live in both sizes. Pieces break off in {len(typical)}, and are at least {critical.WIDER} times as large in the larger world in {len(grow)}\n   regions differ more in the larger world, and twice as much as in the twin: {len(on)} of {len(far)}. Both signs: {len(on & set(grow))}", *sorted(on & set(grow)))


THREE = "C5D1P0-B3c5f1g1h1-X4c1-L7K1-M8c0k0l8p0.5q1w5-T16384-S7694"


def three():
    """Is the one core of three dimensions there again with other seeds, and what does its random twin say?"""
    def play_one(more):
        out = subprocess.run(["nice", "-n", "19", healthy.GOL2, "links", bigger.sized(THREE, 16384, more), str(STEPS)], capture_output=True, text=True, check=True).stdout
        edges = [tuple(map(int, l.split())) for l in out.splitlines()]
        return {str(more): space.read_core(np.array(edges, dtype=np.int64)), f"{more} twin": space.read_core(np.array(knots.dealt(edges, 1), dtype=np.int64))}
    with ThreadPoolExecutor(2) as pool: rows = {k: v for part in pool.map(play_one, range(0, 7000, 1000)) for k, v in part.items()}
    cores.table(rows.items())


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": play(int(sys.argv[2]) if len(sys.argv) > 2 else 4)
    else: {"choose": choose, "three": three, "read": read}[what]()
