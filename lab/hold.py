"""Holds the new engine against the old one: the same world in both, several seeds, averages side by side.

    python3.12 lab/hold.py play [workers]   plays what is missing: every world of lab/targets.py, made small, 3 seeds, 256 steps
    python3.12 lab/hold.py                  what fits and what does not
    python3.12 lab/hold.py world NUMBER     plays one old world in both and shows it
    python3.12 lab/hold.py rules            a plain world, and the same with one rule changed at a time: which rule does not fit?

The two never have the same luck, so only averages can agree. A reading fits if the two middles are no farther apart
than the seeds of the two engines are among themselves, or than a tenth.
"""
import json, os, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
import carry, targets

STORE = f"{carry.HERE}/notebook/data/hold.jsonl"
TOKENS, STEPS, SEEDS, PATIENCE = 4096, int(os.environ.get("STEPS", 256)), int(os.environ.get("SEEDS", 3)), 240
SHOW = ["all_agents", "links_per_agent", "births", "deaths", "gini", "in_core", "clustering", "distance", "top_hub"]


def small(address):
    return subprocess.run([carry.OLD, "name", f"{address};total_tokens={TOKENS}"], capture_output=True, text=True, check=True).stdout.strip()


def last(program, number, steps=STEPS):
    try: out = subprocess.run(["nice", "-n", "19", program, "run", number, str(steps)], capture_output=True, text=True, timeout=PATIENCE)
    except subprocess.TimeoutExpired: return {"end": "too slow"}
    if out.returncode: return {"end": "broken: " + out.stderr.strip()[-300:]}
    *looks, end = map(json.loads, out.stdout.splitlines())
    r = looks[-1]["readings"] if looks else {}
    r.setdefault("all_agents", r.get("agents", 0))
    return {"end": end["end"], "step": end["step"], "seconds": end["seconds"], **{k: r.get(k) for k in SHOW}}


def both(kind, address, k, steps=STEPS):
    """One seed of a world in both engines."""
    seed = 70000 + k
    words, lost = carry.carry(address)
    return {"kind": kind, "world": address, "seed": k, "lost": lost, "old": last(carry.OLD, f"{address};seed={seed}", steps), "new": last(carry.NEW, f"{words},seed={seed}", steps)}


def show(rows):
    """What the seeds of one world say, and how many readings do not fit."""
    off, cells = 0, []
    for key in SHOW:
        a, b = ([r[e][key] for r in rows if r[e].get(key) is not None] for e in ("old", "new"))
        if not a and not b: continue
        if not a or not b:
            cells.append(f"{key} {statistics.median(a or b):.3g} only {'old' if a else 'new'}")
            continue
        x, y = statistics.median(a), statistics.median(b)
        far = abs(x - y) > max(max(a) - min(a), max(b) - min(b), 0.1 * max(abs(x), abs(y)), 0.005)
        off += far
        cells.append(f"{key} {x:.3g} {y:.3g}{' !!' if far else ''}")
    ends = {e: sorted({r[e]["end"][:60] for r in rows}) for e in ("old", "new")}
    time = [sum(r[e].get("seconds") or 0 for r in rows) for e in ("old", "new")]
    return off, "   ".join(cells) + (f"   ends {ends['old']} {ends['new']}" if ends["old"] != ends["new"] or ends["old"] != ["asked"] else "") + f"   seconds {time[0]:.1f} {time[1]:.1f}"


def rows():
    return [json.loads(x) for x in open(STORE)] if os.path.exists(STORE) else []


def play(workers):
    have, lock = {(r["world"], r["seed"]) for r in rows()}, threading.Lock()
    todo = [(kind, small(x), k) for k in range(SEEDS) for kind, x, _ in targets.worlds()]

    def one(job):
        row = both(*job)
        with lock, open(STORE, "a") as f: f.write(json.dumps(row) + "\n")
    with ThreadPoolExecutor(workers) as pool: list(pool.map(one, [j for j in todo if (j[1], j[2]) not in have]))


PLAIN = "C3D0F1P0-B0H0-X0-L0K0-M1-R0f1000-T4096-S1"
ONE = (os.environ.get("ONE") or "C1 C2 C5 D1 D2 F0 F2 F3 P1 P2 P3 B1 B2 B3 H1 H2 H3 H4 X1 X2 X3 X4 L1 L2 L3 L4 L5 L6 L7 L8 K0 K1 K3 M0 M2 M3 M4 M5 M8 R1 R2 Ci2 Ck0.3 Bl3 Xa6 Mu63 Ml6").split()


def rules(workers=3):
    """The plain world alone comes first."""
    worlds = [small(PLAIN)]
    for x in ONE:
        try: worlds.append(small(PLAIN + x))
        except subprocess.CalledProcessError: print(x, "does not go with the plain world")
    with ThreadPoolExecutor(workers) as pool: all_ = list(pool.map(lambda j: both("", *j), [(x, k) for x in worlds for k in range(SEEDS)]))
    for k, x in enumerate(worlds):
        off, line = show(all_[k * SEEDS:(k + 1) * SEEDS])
        print(f"{off} off  {x}\n     {line}   {'; '.join(all_[k * SEEDS]['lost'])}")


def read():
    of = {}
    for r in rows(): of.setdefault((r["kind"], r["world"]), []).append(r)
    fits = 0
    for (kind, world), some in of.items():
        off, line = show(some)
        fits += off == 0
        print(f"{kind} {off} off  {world}\n     {line}" + (f"\n     lost: {'; '.join(some[0]['lost'])}" if some[0]["lost"] else ""))
    print(fits, "of", len(of), "worlds fit in all readings")


if __name__ == "__main__":
    if sys.argv[1:2] == ["play"]: play(int(sys.argv[2]) if len(sys.argv) > 2 else 2)
    elif sys.argv[1:2] == ["rules"]: rules()
    elif sys.argv[1:2] == ["world"]:
        some = [both("", small(sys.argv[2]), k) for k in range(SEEDS)]
        print(carry.number(small(sys.argv[2]))[0], show(some)[1], some[0]["lost"], sep="\n")
    else: read()
