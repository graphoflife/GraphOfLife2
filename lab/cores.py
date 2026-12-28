"""Branch T, T6: has any of our laws a core of three dimensions?

    python3.12 lab/cores.py play [workers]    plays the worlds that are still missing, then reads them
    python3.12 lab/cores.py again [workers]   T9: the one large world with such a core, played with six other seeds
    python3.12 lab/cores.py                   reads them, from notebook/data/cores.jsonl

First round: every law that was ever played, none left out, and DRAWN laws drawn by chance from those never played. Each is
played once with 16,384 tokens for 1,024 steps. Leaves, branches and threads are taken off (`space.core`), then the core is read.
Second round: the laws that came nearest to three dimensions, at most FINAL, are played with 262,144 tokens for 4,096 steps.
The search answers how common such cores are, not whether the rarest law among those never played has one.
"""
import json, os, random, resource, statistics, subprocess, sys
from concurrent.futures import ProcessPoolExecutor, as_completed
import numpy as np
import atlas, space
from number import bare, name as numbered, read

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2, STORE = f"{HERE}/engine/target/release/gol2", f"{HERE}/notebook/data/cores.jsonl"
DRAWN, FINAL = 3000, 40
AGAIN = [f"C2D0F3P2-B0H3-X2-L0K0-M2-T262144-S{s}" for s in range(8, 14)]
SMALL, LARGE = (16384, 1024), (262144, 4096)  # tokens and steps


def first_round():
    """The games and minds of a law that was played are those of its world with the most agents."""
    best = {}
    for address, law, n in atlas.connect().execute("select address, law, json_extract(readings, '$.agents') from runs where state='done'"):
        if (n or 0) >= best.get(bare(law), (-1,))[0]:
            best[bare(law)] = (n or 0, f"{bare(law)}-M{read(address)['M']}" + "".join(f"-{at}{read(address)[at]}" for at in ("Mu", "Cg") if at in read(address)))
    every = subprocess.run([GOL2, "laws"], capture_output=True, text=True, check=True).stdout.split()
    new = random.Random("T6").sample([law for law in every if law not in best], DRAWN)
    return [numbered(f"{world}-T{SMALL[0]}-S7") for _, world in best.values()], [numbered(f"{law}-M2-T{SMALL[0]}-S7") for law in new]


def bounded():
    resource.setrlimit(resource.RLIMIT_AS, (1 << 30, 1 << 30))


def one(job):
    """A law whose links grow without bound runs out of its gigabyte or its ten minutes. Then there is nothing to read."""
    address, steps = job
    try:
        out = subprocess.run([GOL2, "links", address, str(steps)], capture_output=True, text=True, timeout=600, preexec_fn=bounded)
    except subprocess.TimeoutExpired:
        return address, {"agents": 0, "stopped": "time"}
    if out.returncode:
        return address, {"agents": 0, "stopped": "memory"}
    links = np.array(out.stdout.split(), dtype=np.int64).reshape(-1, 2)
    return address, space.read_core(links) if len(links) else {"agents": 0, "stopped": "empty"}


def kept():
    return {r["address"]: r["core"] for r in map(json.loads, open(STORE))} if os.path.exists(STORE) else {}


def off(r, d=3):
    """How far room and walk are from d dimensions: the worse of the two."""
    return max(abs(r["room"] - d), abs(r["walk"] - d))


def is_core(r, d=3):
    return r["agents"] >= 300 and off(r, d) <= 0.5 and r["torn"] >= 0.9


def table(rows):
    print(f"{'':<36}{'agents':>8}{'core':>7}{'links':>7}{'hub':>6}{'far':>7}{'room':>7}{'walk':>7}{'torn':>7}{'surface':>9}{'space':>7}")
    for a, r in rows:
        print(f"{a:<36}{r['agents']:>8}{r['core']:>7.2f}{r['links_per_agent']:>7.2f}{r['hub']:>6}{r['distance']:>7.1f}{r['room']:>7.2f}{r['walk']:>7.2f}{r['torn']:>7.2f}"
              f"{r['in a surface']:>9.2f}{r['in a space']:>7.2f}" + ("  <- three dimensions" if is_core(r) else ""))


def report(names):
    have = kept()
    for title, part in zip(("laws that were played before", "laws drawn by chance from those never played"), names):
        rows = {a: have[a] for a in part if a in have}
        cores = {a: r for a, r in rows.items() if r["agents"] >= 300}
        print(f"\n{title}: {len(rows)} of {len(part)} read, {sum('stopped' in r for r in rows.values())} without an end or empty, {len(cores)} with a core of 300 agents or more")
        print("  of so many dimensions, and it holds:", ", ".join(f"{d}: {sum(is_core(r, d) for r in cores.values())}" for d in (1, 2, 3, 4)))
        table(sorted(cores.items(), key=lambda x: off(x[1]))[:10])
    large = {a: r for a, r in have.items() if read(a)["T"] == str(LARGE[0]) and a not in AGAIN}
    print(f"\nthe nearest ones, played with {LARGE[0]} tokens: {len(large)} read, {sum(is_core(r) for r in large.values())} have a core of three dimensions")
    table(sorted(((a, r) for a, r in large.items() if r["agents"] >= 300), key=lambda x: off(x[1])))


def report_again():
    have = kept()
    rows = [(a, have[a]) for a in AGAIN if a in have]
    print(f"\nthe same law with other seeds: {len(rows)} read, {sum(is_core(r) for _, r in rows)} have a core of three dimensions")
    table([(a, r) for a, r in rows if r["agents"]])


def play(jobs, workers):
    have = kept()
    with ProcessPoolExecutor(workers) as pool, open(STORE, "a") as f:
        for done in as_completed([pool.submit(one, j) for j in jobs if j[0] not in have]):
            address, r = done.result()
            f.write(json.dumps({"address": address, "core": r}, default=float) + "\n")
            f.flush()


if __name__ == "__main__":
    if "again" in sys.argv:
        play([(a, LARGE[1]) for a in AGAIN], int(sys.argv[2]) if len(sys.argv) > 2 else 2)
        report_again()
        sys.exit()
    names = first_round()
    if "play" in sys.argv:
        workers = int(sys.argv[2]) if len(sys.argv) > 2 else 2
        play([(a, SMALL[1]) for a in names[0] + names[1]], workers)
        have = kept()
        near = sorted((a for part in names for a in part if have[a]["agents"] >= 300 and have[a]["torn"] >= 0.9 and off(have[a]) <= 1), key=lambda a: off(have[a]))
        play([(numbered(f"{a}-T{LARGE[0]}"), LARGE[1]) for a in near[:FINAL]], workers)
    report(names)
