"""O5: two questions the author wrote beside the marked worlds. Why does one of them look so 3D? Why does another one collapse?

    python3.12 lab/marked.py play    plays both parts on the old engine, two worlds at a time, into notebook/data/marked.json
    python3.12 lab/marked.py         reads them
    python3.12 lab/marked.py mixed   holds the 3D worlds against networks in which the same agents keep as many links, but to others by chance
"""
import json, os, statistics, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import liked, space

STORE, SEEDS = f"{liked.HERE}/notebook/data/marked.json", 6
FALLS = next(w["world"] for w in liked.marked() if "collapses" in w["marks"])
# One rule changed at a time.
WAYS = {"as it is": "", "nothing is contested, so no mind is copied to a loser": "contested=nothing", "minds are copied without mistakes": "mutation_probability=0",
        "every copy has mistakes": "mutation_probability=1", "nobody dies by chance": "die_by_chance=0", "a parent may not hand over its place": "allow_handover=off"}
AGES = (128, 1024)


def old(*args):
    return subprocess.run(["nice", "-n", "19", liked.GOL2, *map(str, args)], capture_output=True, text=True, check=True).stdout


def fall(job):
    way, k = job
    world = old("name", f"{FALLS};{WAYS[way]}" if WAYS[way] else FALLS).strip().rsplit("-S", 1)[0] + f"-S{201 if k == 0 else 50000 + k}"
    return {"way": way, "seed": k, "world": world, "moments": [{"step": m["step"], "agents": m["shape"]["nodes"], "births": m["lives"]["births"], "deaths": m["lives"]["deaths"]} for m in map(json.loads, old("moments", world, 50, 1000, 50).splitlines())]}


def wide(job):
    world, marks, age = job
    links = [tuple(map(int, l.split())) for l in old("links", world, age).splitlines()]
    return {"world": world, "marks": marks, "age": age, **({k: float(v) for k, v in space.read(links).items()} if len(links) > 100 else {})}


def play():
    # The three marked as 3D. One of them has too many links at step 130, so it is read at the first age only.
    flat = [(w["world"], w["marks"], age) for w in liked.marked() if "3D" in w["marks"] for age in AGES if age == AGES[0] or "-L6" not in w["world"]]
    with ThreadPoolExecutor(2) as pool: out = {"falls": list(pool.map(fall, [(w, k) for w in WAYS for k in range(SEEDS)])), "wide": list(pool.map(wide, flat))}
    json.dump(out, open(STORE, "w"), indent=0)


def read():
    out = json.load(open(STORE))
    print("The world that collapses. It runs down if at the end it has less than half of the most agents it ever had")
    for way in WAYS:
        six = [r for r in out["falls"] if r["way"] == way]
        last = [r["moments"][-1] if r["moments"] else {"step": 0, "agents": 0, "births": 0} for r in six]
        down = sum(l["step"] < 1000 or l["agents"] < max(m["agents"] for m in r["moments"]) / 2 for r, l in zip(six, last))
        print(f"  {way:55} runs down in {down} of {len(six)}   agents at the end {' '.join(str(round(l['agents'])) for l in last):32} births there, for 100 agents: {' '.join(str(round(100 * l['births'], 1)) for l in last)}")
    print("\nThe worlds marked 3D. A space of three dimensions has 2.5 to 3.5 for both kinds of dimension, and holds if 0.9 stay together when 3 of 10 links are cut")
    for r in out["wide"]: print("  step", r["age"], "  ".join(f"{k} {r[k]:.2f}" for k in ("agents", "links_per_agent", "room", "walk", "waist", "torn") if k in r), "  ", ", ".join(r["marks"]))


def mixed():
    """Two links swap one end each, again and again. So every agent keeps its number of links, and all else is chance."""
    for w in [w["world"] for w in liked.marked() if "3D" in w["marks"] and "-L6" not in w["world"]]:
        links = [tuple(map(int, l.split())) for l in old("links", w, AGES[1]).splitlines()]
        show = lambda name, r: print(f"  {name:8}", "  ".join(f"{k} {float(r[k]):.2f}" for k in ("agents", "distance", "room", "walk", "waist", "torn")))
        print(w); show("as it is", space.read(links))
        for seed in range(3):
            luck, now, there = np.random.default_rng(seed), list(links), {frozenset(l) for l in links}
            for _ in range(20 * len(now)):
                i, j = luck.integers(len(now), size=2)
                (a, b), (c, d) = now[i], now[j] if luck.random() < 0.5 else now[j][::-1]
                new = {frozenset((a, d)), frozenset((c, b))}
                if i == j or len(new) < 2 or any(len(n) < 2 or n in there for n in new): continue
                there -= {frozenset((a, b)), frozenset((c, d))}; there |= new
                now[i], now[j] = (a, d), (c, b)
            show("mixed", space.read(now))


if __name__ == "__main__":
    {"play": play, "mixed": mixed}.get(" ".join(sys.argv[1:]), read)()
