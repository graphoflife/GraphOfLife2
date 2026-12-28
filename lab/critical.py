"""Branch K: is there a critical point for a network, and do worlds stand near one by themselves?

    python3.12 lab/critical.py check      do the measures know a critical point when they see one? A torn grid, no world
    python3.12 lab/design.py critical     asks for the worlds of K1
    python3.12 lab/critical.py            K1: the zoom without an end, and the sizes of the pieces that break off
"""
import json, random, statistics, subprocess, sys
import atlas, flow, forecast, growth
from number import read as read_number

SIZES, SEEDS = (16384, 65536, 262144), range(13, 19)
LAWS = {law: 16384 for law in flow.GROW} | {law: 4096 for law in growth.GROWING}
ON, WIDER = 1.2, 1.5


def address(law, tokens, seed, start):
    return forecast.address(law, tokens, seed, start)


def wanted():
    for tokens in SIZES:
        for law, steps in LAWS.items():
            for start in forecast.STARTS:
                for seed in SEEDS:
                    yield tokens, address(law, tokens, seed, start), steps


def pieces(side, keep, seed):
    """A grid closed into a ring both ways keeps each link with this chance. The size of every piece."""
    luck, up = random.Random(seed), list(range(side * side))
    def top(i):
        while up[i] != i:
            up[i] = i = up[up[i]]
        return i
    for i in range(side * side):
        for j in (i - i % side + (i + 1) % side, (i + side) % (side * side)):
            if luck.random() < keep:
                up[top(i)] = top(j)
    size = {}
    for i in range(side * side):
        t = top(i)
        size[t] = size.get(t, 0) + 1
    return sorted(size.values())


def typical(sizes):
    """In how large a piece is an agent, on average?"""
    return sum(s * s for s in sizes) / sum(sizes)


def check():
    print("All pieces but the largest: in how large a piece is an agent, on average?\nlinks kept    128 x 128   256 x 256   512 x 512")
    for keep in (0.40, 0.45, 0.50, 0.55, 0.60):
        print(f"{keep:.0%}        " + "".join(f"{statistics.median(typical(pieces(side, keep, s)[:-1]) for s in seeds):12.1f}" for side, seeds in ((128, range(9)), (256, range(5)), (512, range(3)))))


def ratio(r, end="far"):
    return (r.get(f"clump_{end}") or 0) / (r.get(f"twin.clump_{end}") or 1e9)


def finished(db):
    """The readings of all worlds of K1. Twelve small ones had been played for branch C, before the long ruler was built. They are played again here."""
    seen = {(r["address"], r["steps"]): r["readings"] for r in atlas.finished(db, "K")}
    for _, address, steps in wanted():
        if (address, steps) not in seen and read_number(address)["T"] == "16384" and steps == 4096:
            out = subprocess.run(["nice", "-n", "19", atlas.GOL2, "run", address, str(steps)], capture_output=True, text=True, check=True).stdout
            seen[address, steps] = json.loads(out.splitlines()[-2])["readings"]
    return seen


def read(db):
    seen = finished(db)
    mid = lambda rows, of: statistics.median(map(of, rows))
    on, wider = [], []
    print("Clumping over the twin with the long ruler, middle of six seeds at 16,384, 65,536 and 262,144 tokens. In brackets: with the old ruler of 512 steps.")
    print("power: how fast clumping grows with the surroundings, largest worlds. broken off: in how large a piece is an agent that breaks off, on average?")
    print("law         start                                                times   surroundings   power (twin)   over the twin's largest piece   broken off               largest, share")
    for law, steps in LAWS.items():
        goes, grows = [], []
        for start in forecast.STARTS:
            rows = [[seen.get((address(law, t, s, start), steps)) for s in SEEDS] for t in SIZES]
            if any(r is None for row in rows for r in row):
                print(f"{law}  {start or 'ring':<5}  not finished")
                goes.append(False)
                continue
            m = [mid(row, ratio) for row in rows]
            off = [mid(row, lambda r: r.get("piece_typical", 0)) for row in rows]
            goes.append(m[2] >= ON * m[1])
            grows.append(off[1] >= WIDER * off[0] and off[2] >= WIDER * off[1])
            last = rows[2]
            print(f"{law}  {start or 'ring':<5}  " + "".join(f"{a:7.1f} ({mid(row, lambda r: ratio(r, 'links')):5.1f})" for a, row in zip(m, rows))
                  + f"   {m[2] / max(m[1], 1e-9):5.2f}   {mid(last, lambda r: r['around_far']):12,.0f}   {mid(last, lambda r: r.get('order_far', 0)):5.2f} ({mid(last, lambda r: r.get('twin.order_far', 0)):4.2f})"
                  + f"   {' '.join(f'{mid(row, lambda r: (r.get('clump_far') or 0) / (r.get('twin_piece.clump_far') or 1e9)):8.1f}' for row in rows)}       {' '.join(f'{x:7.1f}' for x in off)}   {mid(last, lambda r: r.get('piece_most', 0) / r['agents']):6.3f}")
        if all(goes):
            on.append(law)
        if len(grows) == 2 and all(grows):
            wider.append(law)
    for name, group in (("flow world", flow.GROW), ("fights", growth.GROWING)):
        print(f"\n{name}: go on at 262,144: {sum(l in on for l in group)} of {len(group)}: {' '.join(l for l in group if l in on)}\n{name}: broken-off pieces grow with the world: {sum(l in wider for l in group)} of {len(group)}: {' '.join(l for l in group if l in wider)}")


if __name__ == "__main__":
    check() if "check" in sys.argv else read(atlas.connect())
