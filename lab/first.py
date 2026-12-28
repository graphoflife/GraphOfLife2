"""Branch N: the most interesting experiments of the first Graph of Life, played again in this engine.

    python3.12 lab/design.py first    asks for the worlds
    python3.12 lab/first.py           reads them
"""
import math, statistics
import numpy as np
import atlas
from number import name as numbered, read as read_number

NEW, TWELVE, DEAD = range(91, 97), range(1, 13), 8


def world(tokens, seed, mind="M5", u="Mu4", law="C3D2F1P2-B1H3-X2-L2K2", end=""):
    return numbered(f"{law}-{mind}-{u}-T{tokens}-S{seed}{end}")


SIZES = (4096, 16384, 65536, 262144)
SHAPE = {t: [world(t, s) for s in NEW] for t in SIZES}
MINDS = {name: [world(16384, s, u=u) for s in TWELVE] for name, u in (("minds that change", "Mu4"), ("minds that never do", "Mu63"))}
WHO = {name: [world(t, s, law=law) for t in (4096, 16384) for s in TWELVE] for name, law in (("the larger stake", "C3D0F1P2-B1H3-X2-L2K2"), ("a raffle", "C3D1F1P2-B1H3-X2-L2K2"), ("coalitions", "C3D2F1P2-B1H3-X2-L2K2"))}
APART = {t: [world(t, s, end="-Xt9") for s in NEW] for t in (16384, 65536)}
MEMORY = [world(4096, s, mind="M1", end="-Mr2") for s in range(91, 139)]
LIVES = {t: [world(t, s, mind="M3") for s in range(91, 103)] for t in (1024, 4096, 16384, 65536)}
ROUNDS = ((SHAPE, 600, "is the original's world the shape it was in the first project?"), (MINDS, 4096, "does it matter that minds change?"),
          (WHO, 4096, "the highest bidder, or a raffle?"), (APART, 4096, "does the original fall to dust when pieces live on?"),
          ({0: MEMORY}, 1024, "does memory win in the original?"), (LIVES, 4096, "do larger worlds of the original live longer?"))


def wanted():
    for groups, steps, why in ROUNDS:
        for addresses in groups.values():
            for a in addresses:
                yield int(read_number(a)["T"]), a, steps, why


def power(x, y):
    """The exponent of a straight line through the logarithms."""
    return float(np.polyfit(np.log(x), np.log(y), 1)[0])


def ranks(v):
    """1 for the smallest; equals share the middle of their places."""
    return [sum(b < a for b in v) + (sum(b == a for b in v) + 1) / 2 for a in v]


def read(db):
    seen = {(r["address"], r["steps"]): r for r in db.execute("select * from runs where state='done' and address like 'C3D_F1P2-B1H3-X2%-L2K2-%'")}
    import json
    def rows(addresses, steps):
        found = [seen.get((a, steps)) for a in addresses]
        return None if None in found else [{**json.loads(r["readings"]), "lived": r["step"], "dead": r["ending"] == "dead" or json.loads(r["readings"]).get("agents", 0) < DEAD} for r in found]
    mid = lambda v, key: statistics.median(r.get(key, 0) for r in v)

    print("N1. Shape and size, after 600 steps\n tokens   agents  agents/token  links/agent   Gini   in loops  clustering  died    agents: fewest, most    without a loop")
    x, agents, links = [], [], []
    for t, a in SHAPE.items():
        if not (v := rows(a, 600)):
            print(f"{t:>7,}  not finished")
            continue
        live = [r for r in v if not r["dead"]]
        x += [t] * len(live); agents += [r["agents"] for r in live]; links += [r["links"] for r in live]
        if live:
            print(f"{t:>7,}  {mid(live, 'agents'):7,.0f}  {mid(live, 'agents_per_token'):8.2f}     {mid(live, 'links_per_agent'):7.2f}      {mid(live, 'gini'):.2f}   {mid(live, 'in_core'):5.2f}     {mid(live, 'clustering'):5.3f}      {len(v) - len(live)} of {len(v)}   {min(r['agents'] for r in live):6,.0f}  {max(r['agents'] for r in live):7,.0f}         {sum(r['links'] < r['agents'] for r in live)}")
    if len(set(x)) > 1:
        x, agents, links = map(np.array, (x, agents, links))
        chance, drawn = np.random.default_rng(1), []
        for _ in range(2000):  # the same number of worlds of each size, drawn again
            i = np.concatenate([chance.choice(w := np.flatnonzero(x == t), len(w)) for t in np.unique(x)])
            drawn.append((power(x[i], agents[i]), power(x[i], links[i])))
        low, high = np.percentile(drawn, [2.5, 97.5], axis=0)
        print(f"agents grow with exponent {power(x, agents):.2f} ({low[0]:.2f} to {high[0]:.2f}), links with {power(x, links):.2f} ({low[1]:.2f} to {high[1]:.2f})")

    print("\nN2. Do minds matter? 16,384 tokens\n                     died   agents   spread of agents   births   spread of births   Gini    without births")
    for name, a in MINDS.items():
        if not (v := rows(a, 4096)):
            print(f"{name:<20} not finished")
            continue
        live = [r for r in v if not r["dead"]]
        spread = lambda key: statistics.stdev(r[key] for r in live) / max(statistics.mean(r[key] for r in live), 1e-9)
        print(f"{name:<20} {len(v) - len(live):>2} of {len(v)}  {mid(live, 'agents'):6,.0f}   {spread('agents'):10.2f}        {mid(live, 'births'):.4f}     {spread('births'):10.2f}        {mid(live, 'gini'):.2f}    {sum(r['births'] < 0.001 for r in live)}")

    print("\nN3. Who wins a place? 4,096 and 16,384 tokens\n                    died: smaller   larger   agents per token   Gini   largest hub")
    for name, a in WHO.items():
        if not (v := rows(a, 4096)):
            print(f"{name:<20} not finished")
            continue
        live = [r for r in v if not r["dead"]] or v
        print(f"{name:<20} {sum(r['dead'] for r in v[:12]):>2} of 12     {sum(r['dead'] for r in v[12:]):>2} of 12   {mid(live, 'agents_per_token'):8.2f}         {mid(live, 'gini'):.2f}   {mid(live, 'top_hub'):.3f}")

    print("\nN4. Without the cull\n tokens   agents   pieces   largest piece: middle, most   alone   worlds with a largest piece under 1%")
    for t, a in APART.items():
        if not (v := rows(a, 4096)):
            print(f"{t:>7,}  not finished")
            continue
        print(f"{t:>7,}  {mid(v, 'all_agents'):7,.0f}  {mid(v, 'pieces'):7,.0f}      {mid(v, 'largest_piece'):.4f}  {max(r['largest_piece'] for r in v):.4f}        {mid(v, 'alone'):.2f}    {sum(r['largest_piece'] < 0.01 for r in v)} of {len(v)}")

    if v := rows(MEMORY, 1024):
        live = [r["rival_agents"] for r in v if not r["dead"]]
        off = 2 * statistics.stdev(live) / math.sqrt(len(live))
        print(f"\nN5. Memory holds {statistics.mean(live):.2f} of the agents (give or take {off:.2f}) in {len(live)} worlds that live of {len(v)}. It has more than nine tenths in {sum(x > 0.9 for x in live)}, less than one tenth in {sum(x < 0.1 for x in live)}")

    print("\nN6. How long worlds live\n tokens   steps lived, middle   still alive after 4,096")
    size, life = [], []
    for t, a in LIVES.items():
        if not (v := rows(a, 4096)):
            print(f"{t:>7,}  not finished")
            continue
        size += [t] * len(v); life += [r["lived"] if r["dead"] else 4096 for r in v]
        print(f"{t:>7,}  {statistics.median(life[-len(v):]):8,.0f}               {sum(not r['dead'] for r in v)} of {len(v)}")
    if len(set(size)) > 1:
        print(f"rank correlation of tokens and life {np.corrcoef(ranks(size), ranks(life))[0, 1]:.2f}")


if __name__ == "__main__":
    read(atlas.connect())
