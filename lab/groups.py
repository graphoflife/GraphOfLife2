"""Branch G: do dense groups stay while the agents in them are replaced?

    python3.12 lab/groups.py play          G1: plays what is missing, four worlds at a time at the lowest priority
    python3.12 lab/groups.py read          G1: the table and the verdict
    python3.12 lab/groups.py play flow     G2: the same for four laws that grow where food runs downhill; and read flow
    python3.12 lab/groups.py try FILE      the same worlds with seed 99, written elsewhere; no finding
    python3.12 lab/groups.py read FILE     reads that file instead
    python3.12 lab/groups.py age [DB]      in which laws are agents still replaced after 4,096 steps? Reads the atlas only

The worlds are played here and not by the lab's queue, which only knows `gol2 run`.
"""
import json, os, sqlite3, statistics, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
import atlas
from number import bare, beside, digit, name as numbered

RESULTS = f"{atlas.ROOT}/notebook/data/groups.jsonl"
WORKERS = 4
# Two laws that grow, then five in which agents are always replaced, from slow to fast.
LAWS = ("C1F1P1-B0H3-X2-L0K0-M2", "C2D1F1P1-B0H3-X2-L1K1-M2", "C1F1P1-B0H3-X2-L4K1-M2", "C3D1F1P2-B0H3-X2-L2K2-M3", "C3D1F0P3-B0H3-X2-L2K0-M3", "C3D2F1P3-B0H3-X2-L2K1-M3", "C2D0F0P1-B0H3-X2-L3K1-M2")
FLOW = ("C4F2P1-B0H3-X2-L2K0-M2", "C4F2P3-B1H4-X2-L4K0-M3", "C4F2P3-B0H3-X2-L4K0-M3", "C4F3P1-B0H3-X2-L4K0-M2")
if sys.argv[-1] == "flow":
    LAWS = FLOW
    sys.argv.pop()
SIZES = (16384, 65536)
STARTS = ("", "-Rf32")
SEEDS = range(11, 17)
FROM, UNTIL, EVERY = 4096, 6144, 1
# Groups must fill this share of all looks at groups to count.
ENOUGH = 0.1
# Where fewer agents than this were replaced while we watched, the question has no meaning.
REPLACED = 0.5
# With fewer worlds in which it has one, a law is not judged.
FEWEST = 4


def worlds(seeds):
    """Address and triangles. With one triangle instead of two only the smaller size is played."""
    for triangles, sizes in ((2, SIZES), (1, SIZES[:1])):
        for tokens in sizes:
            for seed in seeds:
                for law in LAWS:
                    for start in STARTS:
                        yield numbered(f"{law}-T{tokens}-S{seed}{start}"), triangles


def done(path):
    if not os.path.exists(path):
        return {}
    with open(path) as f:
        return {(r["address"], r["triangles"]): r for r in map(json.loads, f)}


def play(path, seeds):
    have = done(path)
    todo = [w for w in worlds(seeds) if w not in have]
    print(f"{len(todo)} worlds to play, {len(have)} are there", flush=True)
    lock, start, count = threading.Lock(), time.time(), [0]

    def one(world):
        address, triangles = world
        out = subprocess.run(["nice", "-n", "19", atlas.GOL2, "groups", address, str(FROM), str(UNTIL), str(EVERY), str(triangles)],
                             capture_output=True, text=True)
        lines = [json.loads(line) for line in out.stdout.splitlines()]
        with lock:
            count[0] += 1
            if out.returncode or not lines or "readings" not in lines[-1]:
                print(f"failed: {address} {out.stderr[-300:]}", flush=True)
                return
            # The three groups that were renewed most often are kept, to look at.
            best = sorted(lines[:-1], key=lambda g: -g["renewed"])[:3]
            with open(path, "a") as f:
                f.write(json.dumps({**lines[-1], "best": best}, separators=(",", ":")) + "\n")
            print(f"{count[0]}/{len(todo)}  {(time.time() - start) / 60:.1f} min  {address}", flush=True)

    with ThreadPoolExecutor(WORKERS) as pool:
        list(pool.map(one, todo))


def read(path, seeds):
    have = done(path)
    columns = ("half_dead", "life", "groups", "twin_groups", "group_size", "core", "kept", "ended", "slid", "moved", "reshaped", "outlived", "outlived_3")
    fewest = min(FEWEST, len(seeds))
    passed, near, verdicts = {}, [], {}
    for triangles, sizes in ((2, SIZES), (1, SIZES[:1])):
        print(f"\nEvery link in at least {triangles} triangle{'s'[:triangles - 1]} of its group. Asked in: worlds where half of the agents were replaced.")
        print("Medians of these worlds; the shares are of all looks at groups.")
        print(f"{'law':<17}{'tokens':>7}{'asked in':>10}{'died':>5}" + "".join(f"{c:>12}" for c in columns) + f"{'enough in':>11}")
        for law in LAWS:
            for tokens in sizes:
                rows = [have[w]["readings"] for s in seeds for start in STARTS if (w := (numbered(f"{law}-T{tokens}-S{s}{start}"), triangles)) in have]
                # A world that died has no lasting group. It counts, with 0.
                died = sum(r["agents"] < 8 for r in rows)
                asked = [r if r["agents"] >= 8 else dict.fromkeys(columns, 0) for r in rows if r["agents"] < 8 or r["replaced"] >= REPLACED]
                print(f"{law:<17}{tokens:>7}{len(asked):>7}/{len(rows):<2}{died:>5}", end="")
                if len(asked) < fewest:
                    print("   too few to judge")
                    continue
                middle = {c: statistics.median(r[c] for r in asked) for c in columns}
                enough = sum(r["outlived"] >= ENOUGH for r in asked)
                print("".join(f"{middle[c]:>12.3f}" if c in columns[5:] else f"{middle[c]:>12,.1f}" for c in columns) + f"{enough:>8}/{len(asked)}")
                # By chance there must be fewer than half as many groups.
                verdicts[law, tokens, triangles] = middle["outlived"] >= ENOUGH and middle["twin_groups"] * 2 < middle["groups"]
                if triangles == 2 and verdicts[law, tokens, triangles]:
                    passed.setdefault(law, []).append(tokens)
                elif triangles == 2 and enough * 4 >= len(asked):
                    near.append((law, tokens))
    missing = sum(w not in have for w in worlds(seeds))
    print(f"\n{missing} worlds are missing, so this is not the result" if missing else "\nall worlds are played")
    counts = len(passed) >= 2 or any(len(t) == len(SIZES) for t in passed.values())
    print("groups that outlive their members:", "SHOWN" if counts else "NOT SHOWN" if passed or near else "TOO SMALL TO MATTER", passed or "", near or "")
    other = [law for law in LAWS if (law, SIZES[0], 1) in verdicts and (law, SIZES[0], 2) in verdicts and verdicts[law, SIZES[0], 1] != verdicts[law, SIZES[0], 2]]
    print("one triangle says otherwise in:", ", ".join(other) or "no law")


def age(path):
    """All laws with loops played for 4,096 steps at both sizes, with minds that remember or listen. Young: half of the agents were born in the last 1,024 steps."""
    rows = {}
    for address, law, tokens, ending, r in sqlite3.connect(f"file:{path}?mode=ro", uri=True).execute(
            "select address, law, tokens, ending, readings from runs where state='done' and steps=4096 and branch in ('A','C','E','F')"):
        if tokens in SIZES and digit(address, "M") in "23" and not beside(address, "Mu", "Xt", "Mr"):
            rows.setdefault(bare(law), []).append((tokens, ending, json.loads(r)))
    print(f"{'law':<11}{'worlds':>7}{'young':>7}{'stopped':>9}{'died':>6}{'median age':>12}{'births':>9}{'loops':>7}   births: for each agent and step")
    for law, v in sorted(rows.items(), key=lambda x: statistics.median(r.get("median_age", 0) for _, _, r in x[1])):
        middle = {k: statistics.median(r.get(k, 0) for _, _, r in v) for k in ("median_age", "births", "loops_per_agent")}
        if len({t for t, _, _ in v}) < 2 and law not in {bare(x) for x in LAWS} or middle["loops_per_agent"] < 1:
            continue
        young = sum(e == "asked" and r["median_age"] < 1024 for _, e, r in v)
        print(f"{law:<11}{len(v):>7}{young:>7}{sum(e == 'still' for _, e, _ in v):>9}{sum(r['agents'] < 8 for _, _, r in v):>6}"
              f"{middle['median_age']:>12,.0f}{middle['births']:>9.4f}{middle['loops_per_agent']:>7.1f}")


if __name__ == "__main__":
    what, path = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None
    if what == "try":
        play(path, (99,))
    elif what == "play":
        play(RESULTS, SEEDS)
    elif what == "read":
        read(path or RESULTS, (99,) if path else SEEDS)
    elif what == "age":
        age(path or atlas.PATH)
