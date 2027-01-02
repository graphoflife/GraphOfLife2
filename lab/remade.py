"""U20: is the structure of the new engine's worlds made all the time, or only left over? The question of branch J, over all settings.

    python3.12 lab/remade.py play [workers]   one line for each world in notebook/data/remade.jsonl. Needs the draws U17 and U18
    python3.12 lab/remade.py                  reads them

Each world is played for 1,024 steps. Then all its links are dealt out again by chance (everybody keeps its tokens, its mind and its number of links), and
it goes on for 1,024 steps. The same world is also left alone. The marks are those of U7.
"""
import json, os, random, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import larger, worlds

STORE, MANY, STEPS = f"{worlds.ROOT}/notebook/data/remade.jsonl", 200, 1024


def rows():
    return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def play(workers):
    have, lock = {r["world"] for r in rows()}, threading.Lock()
    some = [larger.sized(r["world"], 4) for r in random.Random(2200).sample(larger.drawn(worlds.connect()), MANY)]

    def one(world):
        got = subprocess.run(["nice", "-n", "19", "prlimit", "--cpu=1800", worlds.LIFE, "dealt", world, str(STEPS), str(STEPS)], capture_output=True, text=True)
        lines = [json.loads(l) for l in got.stdout.splitlines() if l.endswith("}")]
        looks = [{"dealt": l["dealt"], "after": l["after"], "clumps": larger.clumps(l["readings"]), "agents": l["readings"]["agents"], "births": l["readings"]["births"]} for l in lines if "readings" in l]
        with lock, open(STORE, "a") as f: f.write(json.dumps({"world": world, "looks": looks, "end": lines[-1].get("end", "cut off") if lines else "cut off"}) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, [w for w in some if w not in have]))
    # `dealt` reads a world only around the deal. For the Atlas the world left alone is played like all others.
    worlds.ask(worlds.connect(), some, STEPS, "U20", "left alone, beside the same world with its links dealt out again", 900)


def verdict(r):
    """What came back of what stands above chance: made again if half of it or more, left over if less than a quarter."""
    at = {(l["dealt"], l["after"]): l["clumps"] - 1 for l in r["looks"]}
    if r["end"] != "asked" or (False, STEPS) not in at or (True, STEPS) not in at or at[False, 0] < 0.5: return "cannot be asked"
    if at[False, STEPS] < at[False, 0] / 2: return "does not keep it when left alone"
    back = at[True, STEPS] / at[False, STEPS]
    return "made again" if back >= 0.5 else "left over" if back < 0.25 else "between"


def read():
    done = rows()
    kinds = {}
    for r in done: kinds.setdefault(verdict(r), []).append(r)
    print(f"{len(done)} of {MANY} worlds are played: " + ", ".join(f"{len(v)} {k}" for k, v in sorted(kinds.items(), key=lambda x: -len(x[1]))))
    births = lambda r: next(l["births"] for l in r["looks"] if not l["dealt"] and l["after"] == STEPS)
    asked = [(k, r) for k in ("made again", "between", "left over") for r in kinds.get(k, [])]
    for name, yes in (("with fights", lambda r: "c" in r["world"].split("-")[0]), ("without fights", lambda r: "c" not in r["world"].split("-")[0]), ("with at least 1 birth for 1,000 agents and step", lambda r: births(r) >= 0.001), ("with fewer births", lambda r: births(r) < 0.001)):
        some = [k for k, r in asked if yes(r)]
        print(f"   {name}: made again in {some.count('made again')} of {len(some)}, left over in {some.count('left over')}")
    half = [next((l["after"] for l in r["looks"] if l["dealt"] and l["after"] and l["clumps"] - 1 >= (next(x["clumps"] for x in r["looks"] if not x["dealt"] and x["after"] == STEPS) - 1) / 2), None) for r in kinds.get("made again", [])]
    if half: print("   half of it is back after so many steps, in the middle:", statistics.median(h for h in half if h))


if __name__ == "__main__":
    play(int(sys.argv[2]) if len(sys.argv) > 2 else 2) if sys.argv[1:2] == ["play"] else read()
