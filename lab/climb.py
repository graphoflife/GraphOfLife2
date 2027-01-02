"""T20: is there another way to three dimensions? Laws are changed one answer at a time, and what comes nearer to a space stays.

    python3.12 lab/climb.py play [workers]   climbs, one line for each climb in notebook/data/climb.jsonl. Needs the draws U17 and U18
    python3.12 lab/climb.py                  reads them

Every world that is tried goes to the Atlas. The first six climbs ended before that was so. Their tries are found again by `tried`.

Each climb begins with a world drawn by chance that is awake. In each try one answer is changed, or a phase is taken out, put in or moved. A law stays if its
network comes nearer to three dimensions by both numbers of engine/src/shape.rs, is in one piece, large enough and awake, and does not fall apart when 3 of 10 links are torn. Half of the climbs may use every
rule. The other half may not use the five answers that were made for spaces: the two borders along which a mother shares her links, the death that leaves
no trace, and the two rules of T22. The climbs play worlds with 16,384 tokens. In the end each law is played with 16 times more of everything and three new seeds, and measured as in branch T.
"""
import json, os, random, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import larger, space, spaces, worlds

STORE, CLIMBS, TRIES, STEPS, MANY = f"{worlds.ROOT}/notebook/data/climb.jsonl", 12, 400, 512, 1000
CHOSEN = f"{worlds.ROOT}/notebook/data/climb-starts.json"
MADE = {"offered": ("border", "fair"), "gap": ("clean",), "heir": ("fewest",), "struck": ("fewest",)}
LETTERS = "ifgcbnudm"
TRIED = "tried in the search for other ways to three dimensions"
# What both numbers say about spaces of three dimensions of this size that we know. By distances small ones seem to have more: 3.5 and 3.6.
AS_A_SPACE = (("dimension", 2.9, 3.6), ("dimension_walk", 2.8, 3.2))


def rows():
    return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def far(world, than=9.0):
    """How far from a space that lives. 0: three dimensions by both numbers, in one piece, large enough, awake, and it holds. 9: dead.
    Whether it holds is only asked if it is nearer than `than` without that, because the world must be played once more for it."""
    try: out = subprocess.run(["nice", "-n", "19", "prlimit", "--cpu=40", worlds.LIFE, "run", world, str(STEPS), str(STEPS + 1)], capture_output=True, text=True)
    except OSError: return 9.0
    lines = [json.loads(l) for l in out.stdout.splitlines() if l.endswith("}")]
    if not out.returncode and len(lines) > 1: worlds.keep(worlds.connect(), world, STEPS, "T20", TRIED, lines[-2:-1], lines[-1])
    if out.returncode or len(lines) < 2 or lines[-1].get("end") != "asked": return 9.0
    r, s = lines[-2]["readings"], lines[-2]["shape"]
    if s["nodes"] * s["largest"] < larger.LEAST: return 9.0
    turned = min(r["births"], r["deaths"])
    near = sum(max(0.0, low - (s.get(k) or 0), (s.get(k) or 0) - high) for k, low, high in AS_A_SPACE) + 3 * max(0.0, 0.95 - s["largest"]) + max(0.0, 1 - s["nodes"] * s["largest"] / MANY) + max(0.0, 1 - turned / 0.001)
    if near >= than: return near
    got = subprocess.run(["nice", "-n", "19", worlds.LIFE, "links", world, str(STEPS)], capture_output=True, text=True)
    links = [tuple(map(int, l.split())) for l in got.stdout.splitlines()]
    return near + 3 * max(0.0, 0.9 - float(space.torn(space.Net(links), np.random.default_rng(1))))


def changed(world, luck, free):
    """The world with one thing changed, or nothing if that makes no world."""
    now = larger.told(world)
    order = now["order"]["word"]
    if luck.random() < 0.2:
        at = luck.randrange(len(order) + 1)
        kind = luck.choice(["out", "in", "move"])
        if kind == "in": order = order[:at] + luck.choice(LETTERS) + order[at:]
        else:
            k = luck.randrange(len(order))
            rest = order[:k] + order[k + 1:]
            order = rest if kind == "out" else rest[:at] + order[k] + rest[at:]
        words = f"order={order}"
    else:
        s = luck.choice([s for s in SETTINGS if s["name"] not in ("order", "tokens", "seed", "layers") and not now[s["name"]]["idle"]])
        may = [a["word"] for a in s["answers"]] or s["offers"]
        if not free: may = [a for a in may if a not in MADE.get(s["name"], ())]
        words = f"{s['name']}={luck.choice(may)}"
    try: new = worlds.life("name", f"{world};{words}")[0]
    except subprocess.CalledProcessError: return None
    return new if new != world and worlds.life("name", new)[0] == new else None


SETTINGS = json.loads("".join(worlds.life("all-settings")))


def plain(world):
    now = larger.told(world)
    return all(now[k]["word"] not in v or now[k]["idle"] for k, v in MADE.items())


def starts(db):
    """For each climb a drawn world that is awake. Those that begin without the rules made for spaces serve both halves.
    They are chosen once and written down, since U18 goes on and would change the draw."""
    if not os.path.exists(CHOSEN):
        some, found = [r["world"] for r in larger.drawn(db) if r["tokens"] == 4096 and r["ms"] < 6], []
        for w in random.Random(2000).sample(some, len(some)):
            if plain(w): found.append(larger.sized(w, 4))
            if len(found) == CLIMBS: break
        json.dump({"drawn from": len(some), "worlds": found}, open(CHOSEN, "w"), indent=0)
    return json.load(open(CHOSEN))["worlds"]


def climb(job):
    k, free, world = job
    luck, best, path, tried = random.Random(3000 + 2 * k + free), far(world), [], {world}
    out = {"climb": k, "free": free, "start": world, "from": best}
    for n in range(TRIES):
        new = changed(world, luck, free)
        if not new or new in tried: continue
        tried.add(new)
        # Two seeds, so that one lucky world does not lead the way. The second one only if the first is good.
        seed = new.rsplit("-S", 1)[0]
        f = far(new, best)
        if f < best: f = max(f, far(f"{seed}-S{9000 + n}", best))
        if f < best: world, best = new, f; path.append((n, round(f, 3), new))
        if best <= 0: break
    out |= {"end": world, "to": best, "path": path}
    checks = []
    if best < 1:
        for seed in (8001, 8002, 8003):
            try: checks.append(spaces.look("climb", larger.sized(world, 16, seed), 1024))
            except Exception as why: checks.append({"failed": str(why)[-200:]})
    return out | {"checks": checks}


def tried(row):
    """All worlds that a climb tried, without playing them: its luck is known, and its path says which of them led on. Of each that led on the second seed too."""
    luck, world, out, led = random.Random(3000 + 2 * row["climb"] + row["free"]), row["start"], [row["start"]], {n: w for n, _, w in row["path"]}
    for n in range(TRIES):
        new = changed(world, luck, row["free"])
        if not new or new in out: continue
        out.append(new)
        if n in led:
            assert led[n] == new, "the engine of this climb drew other worlds"
            world = new
        if row["to"] <= 0 and n == max(led): break
    return out + [f"{w.rsplit('-S', 1)[0]}-S{9000 + n}" for n, w in led.items()]


def play(workers):
    have, lock, jobs = {(r["climb"], r["free"]) for r in rows()}, threading.Lock(), []
    for k, w in enumerate(starts(worlds.connect())): jobs += [(k, free, w) for free in (False, True)]

    def one(job):
        r = climb(job)
        with lock, open(STORE, "a") as f: f.write(json.dumps(r) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, [j for j in jobs if j[:2] not in have]))


def checked(row):
    """The larger worlds with which the end of a climb was checked."""
    return [larger.sized(row["end"], 16, seed) for seed in (8001, 8002, 8003)] if row["checks"] else []


def read():
    for free in (False, True):
        some = [r for r in rows() if r["free"] == free]
        good = [r for r in some if sum("room" in c and spaces.three(c) for c in r["checks"]) >= 2]
        print(f"\n{'All rules allowed' if free else 'Without the rules made for spaces'}: {len(some)} of {CLIMBS} climbs, {sum(r['to'] <= 0.5 for r in some)} came near, {len(good)} are spaces in at least 2 of 3 worlds that are 16 times larger")
        for r in sorted(some, key=lambda r: r["to"]):
            told = "  |  ".join(f"room {c['room']:.2f} walk {c['walk']:.2f} torn {c['torn']:.2f} links {c['links_per_agent']:.1f} agents {c['agents']:.0f} clean {c['in a space']:.2f}" if "room" in c else "too small" for c in r["checks"])
            print(f"   {r['from']:.2f} -> {r['to']:.2f} in {len(r['path'])} changes  {r['end']}\n      {told}")


if __name__ == "__main__":
    play(int(sys.argv[2]) if len(sys.argv) > 2 else 2) if sys.argv[1:2] == ["play"] else read()
