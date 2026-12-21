"""Judges growth: does a law's clumping, over that of its random twin, rise with the size of the world?

    python3.12 lab/growth.py screen      the first screen of branch A, by the rule written in tree/A-growing.md
"""
import collections, sys
import atlas
from export import ratio

LETTERS = "CDFPBHXLK"


def by_law(db, branch):
    out = collections.defaultdict(dict)
    for run in atlas.finished(db, branch):
        out[run["law"]][run["tokens"], run["seed"]] = run
    return out


def passes(small, large):
    """Lives with 500 agents at both sizes, clumps twice as much as its twin, and 1.4 times more so than when small."""
    if any(r["ending"] == "dead" or r["readings"]["agents"] < 500 for r in (small, large)):
        return False
    a, b = ratio(small["readings"]), ratio(large["readings"])
    return bool(a and b and b >= 2 and b / a >= 1.4)


def screen(db):
    laws = {law: (r[4096, 1], r[16384, 1]) for law, r in by_law(db, "A").items() if (4096, 1) in r and (16384, 1) in r}
    won = {law for law, pair in laws.items() if passes(*pair)}
    large = sum(1 for pair in laws.values() if all(r["ending"] != "dead" and r["readings"]["agents"] >= 500 for r in pair))
    print(f"{len(laws)} laws, {large} live with 500 agents at both sizes, {len(won)} pass ({100 * len(won) / len(laws):.1f}%)\n")
    print("share that passes, by digit and option")
    for k, letter in enumerate(LETTERS):
        cells = []
        for option in sorted({law[k] for law in laws}):
            group = [law for law in laws if law[k] == option]
            cells.append(f"{option}: {sum(l in won for l in group):>2}/{len(group):<3}")
        print(f"  {letter}  " + "   ".join(cells))
    print("\nlaw        agents       links/agent  clumping over twin   order  clustering  dimension  hub    end")
    for law in sorted(won, key=lambda l: -ratio(laws[l][1]["readings"])):
        a, b = (r["readings"] for r in laws[law])
        print(f"{law}  {a['agents']:>5.0f} {b['agents']:>6.0f}  {b['links_per_agent']:>6.2f}     {ratio(a):>6.2f} {ratio(b):>7.2f}      {b.get('order', float('nan')):>5.2f}  {b['clustering']:>6.3f}   {b['dimension']:>6.2f}   {b['top_hub']:.3f}  {laws[law][1]['ending']}")


if __name__ == "__main__":
    screen(atlas.connect())
