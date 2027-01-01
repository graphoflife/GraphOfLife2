"""O7: how much of a marked world can be taken away before it looks different?

    python3.12 lab/simpler.py play [workers]   one line for each marked world in notebook/data/simpler.jsonl. Needs middle.jsonl of O6
    python3.12 lab/simpler.py                  reads them

One thing is taken away at a time: a phase of the step, or an answer that is not the usual one, or the mind for a smaller one. It stays away if the world has
fewer lines of code then, or as many and a shorter number, and still looks the same. What looks the same is said by the twelve numbers of O4, always held
against the world as it was marked, never against the last step. So small changes cannot add up unseen.
"""
import itertools, json, os, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import carry, liked, middle, worlds

STORE, BASE, TRY, ROUNDS, LATE = f"{liked.HERE}/notebook/data/simpler.jsonl", 11, 3, 3, 4
KEEP = ("order", "tokens", "seed")


def seeded(world, seed):
    return f"{world.rsplit('-S', 1)[0]}-S{seed}"


def look(world, seeds):
    """The twelve numbers of each seed that lives."""
    found = ({"moments": liked.moments(worlds.LIFE, seeded(world, s))[0]} for s in seeds)
    return [liked.numbers(r) for r in found if liked.lives(r)]


class Same:
    """Says how far some seeds of a law are from the world as it was marked. 1 is the limit: of three other seeds of that world, 19 in 20 lie nearer."""
    def __init__(self, base, crowd):
        self.base = np.array(base)
        # A number that never changes between seeds would forbid everything. So a tenth of the spread of drawn worlds is always allowed for.
        self.scale = np.maximum(self.base.std(axis=0, ddof=1), 0.1 * np.subtract(*np.quantile(crowd, [0.75, 0.25], axis=0)))
        picks = [list(p) for p in itertools.combinations(range(len(base)), TRY)]
        self.limit = float(np.quantile([self.far(self.base[p], np.delete(self.base, p, 0)) for p in picks], 0.95))

    def far(self, some, base):
        return float(np.sqrt((((np.median(some, axis=0) - np.median(base, axis=0)) / self.scale) ** 2).mean()))

    def __call__(self, some):
        return self.far(np.array(some), self.base) / self.limit


def usuals():
    """The usual answer to every question, as a word."""
    return {s["name"]: {a["code"]: a["word"] for a in s["answers"]}.get(s["usual"], s["usual"]) for s in json.loads("".join(worlds.life("all-settings")))}


def smaller(world, usual):
    """All that can be taken away, what saves most lines first."""
    now = json.loads("".join(worlds.life("settings", world)))
    order = now["order"]["word"]
    ways = [(f"without the phase {p}", f"order={order[:i]}{order[i + 1:]}") for i, p in enumerate(order) if len(order) > 1]
    ways += [(f"{k}: {v['word']} -> {usual[k]}", f"{k}={usual[k]}") for k, v in now.items() if k not in KEEP and not v["usual"] and not v["idle"]]
    ways += [(f"minds: {now['minds']['word']} -> {m}", f"minds={m}") for m in ("fixed", "compares", "rules") if "m" in order or not now["minds"]["idle"]]
    told = []
    for says, words in ways:
        try: told.append((says, worlds.facts([f"{world};{words}"])[0]))
        except Exception: continue  # Some answers do not go together.
    lines = worlds.facts([world])[0][2]
    return lines, sorted({f[0]: (f[2], f[0], s) for s, f in told if f[0] != world and (f[2], len(f[0])) < (lines, len(world))}.values())


def simplify(job):
    i, said, world, crowd, usual = job
    base = look(world, range(50001, 50001 + BASE))
    out = {"law": i, "said": said, "world": world, "lives": len(base), "lines": worlds.facts([world])[0][2]}
    if len(base) < 8: return out
    same, now, kept, tried, steps = Same(base, crowd), world, True, {}, []
    for _ in range(ROUNDS):
        if not kept: break
        kept, gone = False, set()
        while True:
            _, ways = smaller(now, usual)
            way = next((w for w in ways if w[2] not in gone and w[1] not in tried), None)
            if not way: break
            lines, next_, says = way
            gone.add(says)
            first = look(next_, [50101])
            far = same(first) if first else 9.0
            # One seed alone may lie far off by luck. Only if it lies very far are the others not played.
            if far < 3:
                more = first + look(next_, range(50102, 50101 + TRY))
                far = same(more) if len(more) >= 2 else 9.0
            tried[next_] = far
            steps.append({"what": says, "lines": lines, "far": round(far, 3), "stays": far <= 1})
            if far <= 1: now, kept = next_, True
    end = look(now, range(50201, 50201 + BASE))
    late = lambda w: sum(bool(m) and m[-1]["shape"]["nodes"] * m[-1]["shape"]["largest"] >= liked.LEAST for m in (aged(w, 50301 + k) for k in range(LATE)))
    return out | {"simple": now, "simple_lines": worlds.facts([now])[0][2], "steps": steps, "fresh_lives": len(end), "fresh_far": round(same(end), 3) if len(end) >= 6 else None,
                  "late": late(world), "simple_late": late(now), "mind": [json.loads("".join(worlds.life("settings", w)))["minds"]["word"] for w in (world, now)]}


def aged(world, seed):
    """The world at step 1,024, or nothing."""
    got = subprocess.run(["nice", "-n", "19", "prlimit", f"--cpu={liked.LONGEST}", worlds.LIFE, "moments", seeded(world, seed), "1024", "1024", "8"], capture_output=True, text=True)
    return [json.loads(l) for l in got.stdout.splitlines()] if got.returncode == 0 else []


def rows():
    return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def play(workers):
    have, lock, crowd = {r["law"] for r in rows()}, threading.Lock(), middle.crowd()
    usual = usuals()
    jobs = [(i, w["said"], worlds.life("name", carry.carry(w["world"])[0])[0], crowd, usual) for i, w in enumerate(liked.marked()) if i not in have]

    def one(job):
        r = simplify(job)
        with lock, open(STORE, "a") as f: f.write(json.dumps(r) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, jobs))


def read():
    done = [r for r in sorted(rows(), key=lambda r: r["law"])]
    some = [r for r in done if "simple" in r]
    print(f"{len(done)} marked worlds, {len(some)} of them live with 8 of {BASE} seeds or more")
    for r in some:
        print(f"\n{r['said']}\n   {r['world']}\n   {r['simple']}\n   lines {r['lines']} -> {r['simple_lines']}   mind {' -> '.join(r['mind'])}   fresh seeds: {r['fresh_lives']} of {BASE} live, distance {r['fresh_far']} (limit 1)   at step 1,024: {r['late']} -> {r['simple_late']} of {LATE} live")
        # What was tried last of each thing, and did not go.
        last = {s["what"]: s for s in r["steps"]}
        print("   needed:", ", ".join(f"{s['what']} ({s['far']:.1f})" for s in last.values() if not s["stays"]) or "nothing that was tried")
    if not some: return
    gone = [1 - r["simple_lines"] / r["lines"] for r in some]
    brains = [r for r in some if r["mind"][0] in ("brain", "net")]
    print(f"\nO7a. Lines taken away: {min(gone):.0%} to {max(gone):.0%}, middle {np.median(gone):.0%}")
    print(f"O7b. Worlds with a brain or a net: {len(brains)}. In {sum(r['mind'][1] not in ('brain', 'net') for r in brains)} a simpler mind does")
    print(f"O7c. With fresh seeds {sum(r['fresh_far'] is not None and r['fresh_far'] <= 1 for r in some)} of {len(some)} still look the same")
    title, orders = {p["letter"]: p["title"] for p in json.loads("".join(worlds.life("page")))["phases"]}, [[r[k].split("-")[0][1:] for k in ("world", "simple")] for r in some]
    print("   phases that went, of the worlds that had them:", ", ".join(f"{t} {sum(p in a and p not in b for a, b in orders)} of {sum(p in a for a, _ in orders)}" for p, t in title.items()))
    long = [r for r in some if r["late"] >= 3]
    print(f"O7d. {len(long)} live at step 1,024 in 3 of {LATE} seeds or more. Of their simple forms {sum(r['simple_late'] >= 3 for r in long)} do")


if __name__ == "__main__":
    play(int(sys.argv[2]) if len(sys.argv) > 2 else 2) if sys.argv[1:2] == ["play"] else read()
