"""O4: what do the worlds the author marked have that random ones do not?

    python3.12 lab/liked.py choose           draws the random worlds to compare with. Done once
    python3.12 lab/liked.py play [workers]   plays all of them on the old engine, one line for each in notebook/data/liked.jsonl
    python3.12 lab/liked.py                  reads what there is

The author saw the marked worlds (interesting.json) on the old engine, so they are measured there. `moments` reads a world every 8 steps from
step 64 to 120. The new engine has the same command, so a number found here can be used there.

Twelve numbers were chosen before the run, of shape and of movement. For each, the marked worlds are held against the random ones that live.
"""
import json, math, os, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import numpy as np

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHOSEN, STORE = (f"{HERE}/notebook/data/liked{x}" for x in ("-chosen.json", ".jsonl"))
GOL2 = os.environ.get("GOL2") or f"{HERE}/engine/target/release/gol2"
FROM, UNTIL, EVERY, SEEDS, EACH, LONGEST, LEAST = 64, 120, 8, 6, 20, 300, 50

middle = lambda f: lambda m: statistics.median(f(x) for x in m)
shape = lambda key: middle(lambda x: x["shape"][key])
small = lambda v: math.log(v + 0.001)
NUMBERS = {
    "links": ("links for each agent", shape("links")),
    "loops": ("share of agents in loops or between them", shape("core_2")),
    "triangles": ("share of neighbours that are linked", shape("clustering")),
    "hub": ("share of all agents that the largest hub is linked to", shape("hub")),
    "room": ("dimension by room", shape("dimension")),
    "walk": ("dimension by a random walker", shape("dimension_walk")),
    "waist": ("how hard it is to cut in two", shape("waist_power")),
    "groups": ("how well it falls into groups", shape("communities")),
    "births": ("births for each agent and step", middle(lambda x: small(x["lives"]["births"]))),
    "relinked": ("links made and cut, for each link and step", middle(lambda x: small((x["lives"]["links_made"] + x["lives"]["links_cut"]) / max(x["shape"]["links"], 1e-9)))),
    "swing": ("how much the number of agents changes from moment to moment", lambda m: small(statistics.median(abs(math.log(b["shape"]["nodes"] / a["shape"]["nodes"])) for a, b in zip(m, m[1:])))),
    "drift": ("how much the shape changes from moment to moment", lambda m: statistics.median(x["changed"] for x in m[1:])),
}


def marked():
    return json.load(open(f"{HERE}/lab/interesting.json"))


def jobs():
    """The marked worlds as they were seen, then the random ones, then the marked ones with other seeds."""
    seed = lambda w, k: w if k == 0 else f"{w.rsplit('-S', 1)[0]}-S{50000 + k}"
    return [("marked", k, seed(w["world"], k)) for k in (0,) for w in marked()] + [("random", 0, w) for w in json.load(open(CHOSEN))] + [("marked", k, seed(w["world"], k)) for k in range(1, SEEDS) for w in marked()]


def choose():
    """As many of each size as there are marked worlds of it, times EACH. No two alike."""
    if os.path.exists(CHOSEN): sys.exit("they are drawn already")
    out = []
    for n, w in enumerate(marked()):
        tokens = w["world"].split("-T")[1].split("-")[0]
        out += subprocess.run(["node", f"{HERE}/lab/liked.mjs", tokens, str(EACH), str(4000 + n)], capture_output=True, text=True, check=True).stdout.split()
    # Mixed, so that a part of them is a fair sample too.
    out = [str(x) for x in np.random.default_rng(4).permutation(out)]
    json.dump(out, open(CHOSEN, "w"), indent=0)
    print(len(out), "worlds,", len(set(out)), "different")


def rows():
    return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def moments(program, world):
    """All moments of a world, or why there are none."""
    out = subprocess.run(["nice", "-n", "19", "prlimit", f"--cpu={LONGEST}", program, "moments", world, *map(str, (FROM, UNTIL, EVERY))], capture_output=True, text=True)
    if out.returncode: return [], "too long" if out.returncode < 0 else out.stderr.strip()[-200:]
    return [json.loads(l) for l in out.stdout.splitlines()], ""


def play(workers):
    have, lock = {r["world"] for r in rows()}, threading.Lock()

    def one(job):
        kind, k, world = job
        found, why = moments(GOL2, world)
        keep = ("births", "deaths", "links_made", "links_cut", "gini", "life_kinds", "median_age")
        slim = [{"step": m["step"], "changed": m["changed"], "shape": m["shape"], "lives": {x: m["lives"].get(x, 0) for x in keep}} for m in found]
        with lock, open(STORE, "a") as f: f.write(json.dumps({"kind": kind, "seed": k, "world": world, "why": why, "moments": slim}) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, [j for j in jobs() if j[2] not in have]))


def lives(r):
    """It is there at every moment, and its largest piece never has fewer than 50 agents."""
    return len(r["moments"]) == (UNTIL - FROM) // EVERY + 1 and all(m["shape"]["nodes"] * m["shape"]["largest"] >= LEAST for m in r["moments"])


def numbers(r):
    return [f(r["moments"]) for _, f in NUMBERS.values()]


def gap(a, b):
    """The largest distance between the two heaps: of all limits one could set, the one that parts them best. It sees a heap in the middle too."""
    at = np.concatenate([a, b])
    return max(abs((a <= x).mean() - (b <= x).mean()) for x in at)


def taste(good, rest):
    """Says of any world how much it is like the marked ones. Each number has three fields with a third of the random worlds each. What counts is how
    often marked and random worlds lie in the field. All twelve are added up, none is weighed by hand."""
    cuts = np.quantile(rest, [1 / 3, 2 / 3], axis=0)
    field = lambda x: (x[..., None, :] > cuts).sum(axis=-2)
    share = lambda x: np.stack([(field(x) == k).sum(axis=0) + 1 for k in range(3)]) / (len(x) + 3)
    tell = np.log(share(good) / share(rest))
    return lambda x: np.take_along_axis(tell, field(np.atleast_2d(x)), axis=0).sum(axis=1)


def parted(good, rest):
    """Of a marked and a random world, how often the marked one is told from the other. Each is judged by a taste that never saw it."""
    a = np.array([taste(np.delete(good, i, 0), rest)(good[i])[0] for i in range(len(good))])
    b = np.array([taste(good, np.delete(rest, i, 0))(rest[i])[0] for i in range(len(rest))])
    return float((a[:, None] > b).mean() + (a[:, None] == b).mean() / 2), a, b


def middling(x, rest):
    """How far a world lies from the middle of the random worlds, over all twelve numbers: 0 is the middle itself, 0.5 is beyond all of them."""
    x = np.atleast_2d(x)
    return np.abs((rest[None] < x[:, None]).mean(axis=1) + (rest[None] == x[:, None]).mean(axis=1) / 2 - 0.5).mean(axis=1)


def read(tries=2000):
    done = {r["world"]: r for r in rows()}
    print(len(done), "of", len(jobs()), "worlds are played")
    seen, other = [], []
    for w in marked():
        six = [done.get(j[2]) for j in jobs() if j[0] == "marked" and j[2].rsplit("-S", 1)[0] == w["world"].rsplit("-S", 1)[0]]
        six = [r for r in six if r and lives(r)]
        if not six: print("   left out, lives with no seed:", w["world"]); continue
        if six[0]["seed"]: print("   its own seed does not live, another stands for it:", w["world"])
        seen.append((w, numbers(six[0])))
        other.append([numbers(r) for r in six[1:]])
    all_ = [done[j[2]] for j in jobs() if j[0] == "random" and j[2] in done]
    rest = np.array([numbers(r) for r in all_ if lives(r)])
    good = np.array([x for _, x in seen])
    print(f"{len(good)} marked worlds, {len(rest)} of {len(all_)} random ones live, {sum(r['why'] == 'too long' for r in all_)} took too long")

    luck, both, n = np.random.default_rng(4), np.concatenate([good, rest]), len(good)
    size = [statistics.median(m["shape"]["nodes"] for m in r["moments"]) for r in all_ if lives(r)]
    print(f"   agents, not counted as a number: random {np.quantile(size, [0.25, 0.5, 0.75]).round()}")
    print("\nO4a, O4b. quarter, middle, three quarters. The last column: how often chance alone parts them as far. Below 1 in 240 counts")
    for k, (name, (says, _)) in enumerate(NUMBERS.items()):
        real, mix = gap(good[:, k], rest[:, k]), both[:, k]
        far = 0
        for _ in range(tries):
            order = luck.permutation(len(mix))
            far += gap(mix[order[:n]], mix[order[n:]]) >= real - 1e-12
        tell = lambda x: "  ".join(f"{v:7.3f}" for v in np.quantile(x, [0.25, 0.5, 0.75]))
        print(f"{'*' if (far + 1) / (tries + 1) < 0.05 / len(NUMBERS) else ' '} {name:10} marked {tell(good[:, k])}   random {tell(rest[:, k])}   gap {real:.2f}   {(far + 1) / (tries + 1):.4f}   {says}")
    hub = list(NUMBERS).index("hub")
    print(f"marked worlds with a smaller hub than the middle random world: {(good[:, hub] < np.median(rest[:, hub])).sum()} of {n}")

    won, a, b = parted(good, rest)
    chance = []
    for _ in range(200):
        order = luck.permutation(len(both))
        chance.append(parted(both[order[:n]], both[order[n:]])[0])
    print(f"\nO4c. All twelve together tell the marked world from a random one in {won:.0%} of the pairs. Chance: middle {np.median(chance):.0%}, and as far in {(1 + sum(c >= won for c in chance)) / 201:.3f} of the cases")

    # Not foreseen: the quarters of the marked worlds lie inside those of the random ones in nearly every number. So is it the extremes that they lack?
    a, b = middling(good, rest), middling(rest, rest)
    closer, flat = (a[:, None] < b).mean(), np.concatenate([a, b])
    far = sum((mix[:n, None] < mix[n:]).mean() >= closer for mix in (luck.permutation(flat) for _ in range(5000)))
    print(f"Seen afterwards: the marked world lies closer to the middle of the random ones in {closer:.0%} of the pairs, and chance gets there in {(far + 1) / 5001:.4f} of the cases")

    print("\nO4d. The same laws with other seeds, judged by a taste that never saw this law")
    steady = 0
    for i, ((w, x), more) in enumerate(zip(seen, other)):
        judge = taste(np.delete(good, i, 0), rest)
        place = lambda v: float((judge(rest) < judge(v)[0]).mean())
        rest_of = [place(np.array(v)) for v in more]
        steady += bool(rest_of) and statistics.median(rest_of) > 0.5
        print(f"   above {place(np.array(x)):4.0%} of the random worlds, other seeds {' '.join(f'{p:4.0%}' for p in rest_of) or 'none lives'}   {', '.join(w['marks'])}")
    print(f"   above the middle with other seeds: {steady} of {n}")

    print("\nO4e. Wide in every direction: a walker finds 1.8 dimensions or more, and it is hard to cut in two (0.25 or more)")
    wide = lambda x: x[list(NUMBERS).index("walk")] >= 1.8 and x[list(NUMBERS).index("waist")] >= 0.25
    print(f"   random worlds: {sum(map(wide, rest))} of {len(rest)}")
    for w, x in seen: print(f"   {'wide    ' if wide(x) else 'not wide'} {'  '.join(f'{name} {v:.2f}' for name, v in zip(NUMBERS, x) if name in ('links', 'loops', 'room', 'walk', 'waist', 'groups'))}   {', '.join(w['marks'])}")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": play(int(sys.argv[2]) if len(sys.argv) > 2 else 2)
    else: {"choose": choose, "read": read}[what]()
