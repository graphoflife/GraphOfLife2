"""O6: in the new engine too, do the marked worlds lie closer to the middle than worlds drawn by chance?

    python3.12 lab/middle.py play [workers]   plays them, one line for each in notebook/data/middle.jsonl
    python3.12 lab/middle.py                  reads what there is

O4 saw this on the old engine, after the run. Here the marked laws stand in the new engine, all with 4,096 tokens like the drawn worlds of U17. The drawn
worlds are all of U17, whether they lived to step 1,024 or not, so both heaps must only live from step 64 to 120. Numbers and limits are those of O4.
"""
import json, os, sys, threading
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import carry, liked, worlds

STORE, SEEDS, TOKENS = f"{liked.HERE}/notebook/data/middle.jsonl", 6, 4096


def jobs():
    """First the drawn worlds, then six seeds of each marked law."""
    drawn = [r["world"] for r in worlds.connect().execute("select world from runs where branch='U' and why like 'drawn%' and steps=1024 and state='done' order by id")]
    law = [worlds.life("name", f"{carry.carry(w['world'])[0]};tokens={TOKENS}")[0].rsplit("-S", 1)[0] for w in liked.marked()]
    return [("drawn", i, 0, w) for i, w in enumerate(drawn)] + [("marked", i, k, f"{l}-S{50000 + k}") for k in range(1, SEEDS + 1) for i, l in enumerate(law)]


def rows():
    return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def play(workers):
    have, lock = {(r["kind"], r["world"]) for r in rows()}, threading.Lock()

    def one(job):
        kind, law, k, world = job
        found, why = liked.moments(worlds.LIFE, world)
        alive = liked.lives({"moments": found})
        with lock, open(STORE, "a") as f: f.write(json.dumps({"kind": kind, "law": law, "seed": k, "world": world, "why": why, "numbers": liked.numbers({"moments": found}) if alive else None}) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, [j for j in jobs() if (j[0], j[3]) not in have]))


def crowd():
    """The twelve numbers of every drawn world that lives."""
    return np.array([r["numbers"] for r in rows() if r["kind"] == "drawn" and r["numbers"]])


def read():
    done, rest = rows(), crowd()
    print(len(done), "worlds are played.", len(rest), "of", sum(r["kind"] == "drawn" for r in done), "drawn ones live")
    good, names = [], []
    for i, w in enumerate(liked.marked()):
        # One seed stands for a law, the first that lives. A middle of several would lie nearer to the middle by itself.
        first = next((r for r in sorted((r for r in done if r["kind"] == "marked" and r["law"] == i), key=lambda r: r["seed"]) if r["numbers"]), None)
        if first: good.append(first["numbers"]); names.append(w["said"])
        else: print("   lives with no seed:", w["said"])
    a, b, n = liked.middling(np.array(good), rest), liked.middling(rest, rest), len(good)
    closer, flat, luck = (a[:, None] < b).mean(), np.concatenate([a, b]), np.random.default_rng(6)
    far = sum((mix[:n, None] < mix[n:]).mean() >= closer for mix in (luck.permutation(flat) for _ in range(5000)))
    print(f"O6. {n} marked laws. The marked world lies closer to the middle in {closer:.0%} of the pairs, and chance gets there in {(far + 1) / 5001:.4f} of the cases")
    for x, name in sorted(zip(a, names)): print(f"   {x:.3f}, closer than {(b > x).mean():4.0%} of the drawn worlds   {name}")
    late = {r["world"] for r in worlds.connect().execute("select world, readings from runs where state='done' and step>=steps and steps=1024") if (json.loads(r["readings"] or "{}").get("agents") or 0) >= 50}
    print("\nThe drawn worlds without extremes that also live at step 1,024, the most middling first. Candidates of this one number, nobody has liked them yet")
    for x, r in sorted((liked.middling(r["numbers"], rest)[0], r["world"]) for r in done if r["kind"] == "drawn" and r["numbers"] and r["world"] in late)[:10]: print(f"   {x:.3f}  {r}")


if __name__ == "__main__":
    play(int(sys.argv[2]) if len(sys.argv) > 2 else 2) if sys.argv[1:2] == ["play"] else read()
