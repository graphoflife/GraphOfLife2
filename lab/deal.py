"""Branch J: is the structure only left over from the time when the world filled up?

    python3.12 lab/deal.py play 4      plays what is missing with so many processes, at the lowest priority
    python3.12 lab/deal.py             J1: how much of the clumping comes back after the links were dealt out again
    python3.12 lab/deal.py play 4 flow and
    python3.12 lab/deal.py read flow   J2: the same for the eight laws that grow where food runs downhill
    python3.12 lab/deal.py play 4 crowd and
    python3.12 lab/deal.py read crowd  I9: the same for the two local laws of the flow world
"""
import json, math, os, statistics, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import atlas, growth

FILE = f"{atlas.ROOT}/notebook/data/deal.jsonl"
LASTING = ("C3D2F1P3-B0H3-X2-L2K1", "C2D0F0P1-B0H3-X2-L3K1")  # Here children are born as long as the world lives.
FLOW = ("C4F2P1-B0H3-X2-L2K0", "C4F2P3-B1H4-X2-L4K0", "C4F2P3-B0H3-X2-L4K0", "C4F3P1-B0H3-X2-L4K0", "C4F2P1-B0H4-X2-L4K0", "C4F3P1-B0H4-X2-L0K0", "C4F2P1-B0H3-X2-L0K0", "C4F3P1-B0H3-X2-L0K0")  # From young agents to old.
CROWD = ("C4F3P0-B0H2-X3-L4K0", "C4F3P0-B0H2-X3-L6K0")  # The two local laws of the flow world that grow and live.
LAWS, STARTS, SEEDS, TOKENS, STEPS = {"flow": FLOW, "crowd": CROWD}.get(sys.argv[-1], growth.GROWING + LASTING), ("", "-Rf32"), range(7, 13), 16384, 4096
KEPT = ("agents", "links_per_agent", "clustering", "births", "deaths", "moved", "top_hub")


def load():
    return {(r["address"], r["how"]): r["looks"] for r in map(json.loads, open(FILE))} if os.path.exists(FILE) else {}


def play(at_once):
    done = load()
    todo = [(growth.plain(law, TOKENS, seed, start), how) for seed in SEEDS for law in LAWS for start in STARTS for how in ("deal", "leave")]
    todo = [x for x in todo if x not in done]
    print(len(todo), "worlds to play", flush=True)

    def one(x):
        out = subprocess.run(["nice", "-n", "19", atlas.GOL2, x[1], x[0], str(STEPS)], capture_output=True, text=True, check=True).stdout
        looks = {}
        for line in map(json.loads, out.splitlines()):
            r = line["readings"]
            looks[line["after"]] = {k: r.get(k, 0) for k in KEPT} | {"clumping": r["clump_links"] / r["twin.clump_links"] if r.get("twin.clump_links") else 0}
        return {"address": x[0], "how": x[1], "looks": looks}

    with ThreadPoolExecutor(at_once) as pool, open(FILE, "a") as f:
        for row in pool.map(one, todo):
            f.write(json.dumps(row) + "\n")
            f.flush()


def share(looks, after):
    """1: as much structure as before, on a scale of doublings. 0: none beyond the random twin. A dead world has none."""
    size = lambda look: math.log2(1 + look["clumping"]) - 1 if look else 0
    return size(looks.get(str(after))) / size(looks["0"]) if size(looks["0"]) > 0.3 else None


def read():
    seen = load()
    print("law        start   clumping before   16 later    256   4,096   comes back   left alone   births while dealt   births per 1,000 steps and agent, left alone")
    for law in LAWS:
        for start in STARTS:
            deal, leave = ([v for s in SEEDS if (v := seen.get((growth.plain(law, TOKENS, s, start), how)))] for how in ("deal", "leave"))
            if len(deal) < len(SEEDS) or len(leave) < len(SEEDS):
                print(f"{law}  {len(deal)} and {len(leave)} of {len(SEEDS)} played")
                continue
            mid = lambda rows, at, key: statistics.median(r.get(str(at), {}).get(key, 0) for r in rows)
            part = lambda rows: statistics.median([v for r in rows if (v := share(r, STEPS)) is not None] or [float("nan")])
            print(f"{law}  {start or 'ring':<5}{mid(deal, 0, 'clumping'):14.1f}{mid(deal, 16, 'clumping'):14.1f}{mid(deal, 256, 'clumping'):7.1f}{mid(deal, STEPS, 'clumping'):8.1f}{part(deal):13.2f}{part(leave):13.2f}{mid(deal, STEPS, 'births'):19.5f}{mid(leave, STEPS, 'births') * 1000:19.2f}")


if __name__ == "__main__":
    play(int(sys.argv[2])) if sys.argv[1:2] == ["play"] else read()
