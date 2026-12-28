"""How large are the pieces that "only the largest piece lives on" drops? The three laws with loops, three seeds each.

    python3.12 lab/pieces.py
"""
import json, subprocess
from concurrent.futures import ThreadPoolExecutor
import atlas, growth
from number import name as numbered

TOKENS, STEPS, UP_TO = 16384, 1024, (1, 2, 3, 10, 100)


def dropped(address):
    out = subprocess.run(["nice", "-n", "19", atlas.GOL2, "pieces", address, str(STEPS)], capture_output=True, text=True, check=True).stdout
    return [json.loads(line) for line in out.splitlines()]


if __name__ == "__main__":
    print(f"share of the dropped pieces with at most so many agents, and of the dropped tokens\n\nlaw         pieces  " + "".join(f"{f'up to {k}':>14}" for k in UP_TO) + "   largest")
    for law in growth.LOOPS:
        with ThreadPoolExecutor(3) as pool:
            rows = sum(pool.map(dropped, [numbered(f"{law}-M3-T{TOKENS}-S{s}") for s in (2, 3, 4)]), [])
        pieces, tokens = sum(r["pieces"] for r in rows), sum(r["tokens"] for r in rows)
        part = lambda key, k, all_: sum(r[key] for r in rows if r["size"] <= k) / all_
        print(f"{law}  {pieces:>7}  " + "".join(f"{part('pieces', k, pieces):7.0%}{part('tokens', k, tokens):7.0%}" for k in UP_TO) + f"   {max(r['size'] for r in rows)}")
