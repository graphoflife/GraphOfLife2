"""T19: does a space of three dimensions live in the engine of the page World, and which of its rules does it need? T21: does it last?
T22: does it last if links are spread evenly when somebody dies?

    python3.12 lab/spaces.py play [workers]   plays what is missing, one line for each look in notebook/data/spaces.jsonl
    python3.12 lab/spaces.py                  reads what there is
    python3.12 lab/spaces.py necks FILE       the parts of a network that hang together by few links only. FILE: what `life links WORLD STEP` writes
    python3.12 lab/spaces.py lifetimes [even] plays one world of each kind and says how often everybody was replaced

The law: tokens even out between neighbours; who has at least as many links as all its neighbours has a child; the child takes half of the neighbours
along a fair border, or is not born; a link costs 5 tokens, which it holds; agents die by chance, but only where it leaves no trace.
In one lifetime as many agents die as there are. The networks are measured as in branch T, by lab/space.py.
"""
import json, os, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import space, worlds

STORE, SEEDS = f"{worlds.ROOT}/notebook/data/spaces.jsonl", range(101, 107)
LAW = ("start;order=fbd;flow_amount=level;births=crowded;least_child=60;offered=fair;price=5;gap=clean;by_chance=0.01;birth_turns=chance;death_turns=chance;"
       "minds=fixed;founders=8;ring=6;tokens=262144")
LATER, EVEN = range(201, 207), range(401, 407)
# The two rules of T22, with fast deaths, so that many lifetimes pass.
BOTH = ";struck=fewest;heir=fewest"
# What is changed, and after how many steps it is read. The kinds of T21 begin with "later", those of T22 with "even".
KINDS = {
    "the law": ("", (500, 2000, 4000)),
    "all at once": (";birth_turns=together;death_turns=together", (500, 2000, 4000)),
    "four times larger": (";tokens=1048576", (500, 2000)),
    "deaths 0.3%": (";by_chance=0.003", (4000,)),
    "deaths 3%": (";by_chance=0.03", (4000,)),
    "links are free": (";price=0;least_child=5;tokens=20000", (500, 2000, 4000)),
    "a link costs 2": (";price=2;least_child=24;tokens=131072", (4000,)),
    "a link costs 10": (";price=10;least_child=120;tokens=524288", (4000,)),
    "without: most links first": (";births=can", (4000,)),
    "without: a fair border": (";offered=border", (4000,)),
    "without: no trace": (";gap=heir", (4000,)),
    "without: tokens even out": (";order=bd", (4000,)),
    "a surface at the start": (";founders=6;ring=4;tokens=131072", (500, 4000)),
    "a tangle at the start": (";founders=1000;ring=6;moved=1", (4000,)),
    "later: the law": ("", (4000, 16000, 32000)),
    "later: all at once": (";birth_turns=together;death_turns=together", (4000, 16000, 32000)),
    "later: four times larger": (";tokens=1048576", (16000,)),
    "later: deaths 3%": (";by_chance=0.03", (500, 1000, 2000, 4000)),
    "even: the law": (f"{BOTH};by_chance=0.3", (4000, 16000, 48000)),
    "even: all at once": (f"{BOTH};by_chance=0.3;birth_turns=together;death_turns=together", (4000, 16000, 48000)),
    "even: four times larger": (f"{BOTH};by_chance=0.3;tokens=1048576", (16000,)),
    "even: bad luck 10%": (f"{BOTH};by_chance=0.1", (16000,)),
    "even: bad luck 3%": (f"{BOTH};by_chance=0.03", (16000,)),
    "even: only who takes over": (";heir=fewest;by_chance=0.03", (16000,)),
    "even: only who dies": (";struck=fewest;by_chance=0.3", (16000,)),
    "even: a link costs 2": (f"{BOTH};by_chance=0.3;price=2;least_child=24;tokens=131072", (16000,)),
    "even: a link costs 10": (f"{BOTH};by_chance=0.3;price=10;least_child=120;tokens=524288", (16000,)),
    "even: links are free": (f"{BOTH};by_chance=0.3;price=0;least_child=5;tokens=20000", (16000,)),
    "even: a surface at the start": (f"{BOTH};by_chance=0.3;founders=6;ring=4;tokens=131072", (16000,)),
}


def jobs():
    out = []
    for kind, (change, looks) in KINDS.items():
        law = worlds.life("name", LAW + change)[0].rsplit("-S", 1)[0]
        out += [(kind, f"{law}-S{s}", step) for s in list(LATER if kind.startswith("later") else EVEN if kind.startswith("even") else SEEDS)[:3 if "larger" in kind else 6] for step in looks]
    return out


def lifetimes(some=""):
    """The share of agents that die in a step, added up over all steps. Only the kinds that begin so."""
    for kind, (_, looks) in KINDS.items():
        if not kind.startswith(some): continue
        if "four times larger" in kind: continue  # slow, and the same law
        world = next(w for k, w, _ in jobs() if k == kind)
        out = [json.loads(l) for l in worlds.life("run", world, max(looks), 999999)]
        before, died, told = 0, 0.0, []
        for l in out[:-1]:
            died += (l["step"] - before) * l["readings"]["deaths"]
            before = l["step"]
            if before >= 500: told.append(f"{before}: {died:.1f}")
        print(f"{kind:30}" + (", ".join(told) or "-") + f"   ends {out[-1]['end']} at step {out[-1]['step']}", flush=True)


def rows():
    return [json.loads(l) for l in open(STORE) if l.endswith("\n")] if os.path.exists(STORE) else []


def look(kind, world, step):
    got = subprocess.run(["nice", "-n", "19", "prlimit", "--cpu=1800", worlds.LIFE, "links", world, str(step)], capture_output=True, text=True)
    links = [tuple(map(int, l.split())) for l in got.stdout.splitlines()]
    out = {"kind": kind, "world": world, "step": step, "links": len(links), "failed": got.returncode}
    if len(links) < 200 or got.returncode: return out
    surface, clean = space.inside(links)
    return out | {k: float(v) for k, v in space.read(links).items()} | {"in a surface": float(surface), "in a space": float(clean)}


def play(workers):
    have, lock = {(r["world"], r["step"]) for r in rows()}, threading.Lock()

    def one(job):
        r = look(*job)
        with lock, open(STORE, "a") as f: f.write(json.dumps(r) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, [j for j in jobs() if (j[1], j[2]) not in have]))


def three(r):
    """Three dimensions by both numbers, and it holds when 3 of 10 links are torn."""
    return all(2.5 <= r.get(k, 0) <= 3.5 for k in ("room", "walk")) and r["torn"] >= 0.9


def read():
    groups = {}
    for r in rows(): groups.setdefault((r["kind"], r["step"]), []).append(r)
    print(f"{'':30}{'step':>6} worlds spaces  clean agents  links  room  walk  hub  torn   (the middle of the worlds)")
    for kind, (_, looks) in KINDS.items():
        for step in looks:
            some = groups.get((kind, step), [])
            seen = [r for r in some if "room" in r]
            mid = lambda k: statistics.median(r[k] for r in seen) if seen else float("nan")
            clean = "in a surface" if "a surface" in kind else "in a space"
            print(f"{kind:30}{step:>6} {len(some):>6} {sum(three(r) for r in seen):>6}  {mid(clean):.3f} {mid('agents'):>6.0f}  {mid('links_per_agent'):.2f}  {mid('room'):.2f}  {mid('walk'):.2f} {mid('hub'):>4.0f}  {mid('torn'):.2f}   lowest clean share {min((r[clean] for r in seen), default=0):.3f}")


def necks(links, narrow=60, least=50):
    """Cuts a network wherever at most `narrow` links join two parts of at least `least` agents each: how large the parts are, and how many links each cut has.
    A cut lies between two distances from an agent at an end, so a neck that is bent may be missed."""
    near = {}
    for a, b in links:
        near.setdefault(a, set()).add(b)
        near.setdefault(b, set()).add(a)

    def far(some, start):
        away, wave = {start: 0}, [start]
        while wave:
            new = {b for a in wave for b in near[a] if b in some and b not in away}
            away |= dict.fromkeys(new, away[wave[0]] + 1)
            wave = list(new)
        return away

    todo, parts, cuts = [set(near)], [], []
    while todo:
        some, best, end = todo.pop(), (narrow + 1, None), None
        for _ in range(6):
            away = far(some, min(some) if end is None else end)
            end = max(away, key=lambda a: (away[a], a))
            for k in range(away[end]):
                inner = {a for a in away if away[a] <= k}
                if min(len(inner), len(some) - len(inner)) < least: continue
                best = min(best, (sum(b in some and b not in inner for a in inner if away[a] == k for b in near[a]), inner), key=lambda x: x[0])
        if best[1] is None: parts.append(len(some)); continue
        cuts.append(best[0])
        todo += [best[1], some - best[1]]
    return sorted(parts, reverse=True), sorted(cuts)


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else ""
    play(int(sys.argv[2]) if len(sys.argv) > 2 else 2) if what == "play" else lifetimes(*sys.argv[2:3]) if what == "lifetimes" else print(*necks([tuple(map(int, l.split())) for l in open(sys.argv[2])])) if what == "necks" else read()
