"""U4: which of the worlds drawn by chance have more structure when they are larger, and do so again with new seeds?

    python3.12 lab/bigger.py play [workers]   plays the living worlds of U3 with 16,384 tokens, then chooses, then plays the chosen ones with new seeds
    python3.12 lab/bigger.py                  reads what there is

One line for each world goes to notebook/data/fresh-bigger.jsonl. The choice is made once and goes to notebook/data/fresh-bigger-chosen.json.
"""
import json, os, random, statistics, sys
import fresh, healthy, shared

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-bigger{x}" for x in ("-chosen.json", ".jsonl"))
SMALL, LARGE, STEPS, OTHERS, NEW, PATIENCE = 4096, 16384, 1024, 40, (1000, 2000, 3000), 7200


def living():
    return [r for r in fresh.rows(shared.STORE) if fresh.alive(r)]


def sized(address, tokens, more=0):
    """The same world with other tokens and another seed."""
    seed = int(address.split("-s")[1].split("-")[0])
    return address.replace(f"-t{SMALL}-", f"-t{tokens}-").replace(f"-s{seed}", f"-s{seed + more}", 1)


def first():
    return [("first look", sized(r["address"], LARGE), STEPS) for r in living()]


def second():
    chosen = json.load(open(CHOSEN)) if os.path.exists(CHOSEN) else {}
    return [(kind, sized(a, t, n), STEPS) for n in NEW for kind, worlds in chosen.items() for a in worlds for t in (SMALL, LARGE)]


def jobs():
    return first() + second()


def clumps(row):
    """How many times more a world clumps than its twin. One that does not live, or is too small to say, counts as 0."""
    return (shared.over(row["readings"]) or 0.0) if row and fresh.alive(row) else 0.0


def passes(small, large):
    return large >= 2 and large >= 1.4 * small


def looks():
    """Every living world of U3 with its clumping in both sizes, as far as it is played."""
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    return {r["address"]: (clumps(r), clumps(seen[b])) for r in living() if (b := sized(r["address"], LARGE)) in seen}


def choose():
    have = looks()
    won = [a for a, two in have.items() if passes(*two)]
    others = random.Random(1005).sample(sorted(set(have) - set(won)), OTHERS)
    json.dump({"seems to grow": won, "others": others}, open(CHOSEN, "w"), indent=0)


def read():
    have, all_of = looks(), living()
    won = [a for a, two in have.items() if passes(*two)]
    both = [b / a for a, b in have.values() if a > 0 and b > 0]
    print(f"First look: {len(have)} of {len(all_of)} worlds are played with {LARGE} tokens. {sum(b > 0 for _, b in have.values())} can be read there. {len(won)} seem to grow, {len(won) / max(1, len(have)):.0%}")
    if both:
        print(f"The middle rise from {SMALL} to {LARGE} tokens is {statistics.median(both):.2f}, in {len(both)} worlds that can be read in both")
    if not os.path.exists(CHOSEN):
        return
    seen = {r["address"]: r for r in fresh.rows(STORE)}
    for kind, worlds in json.load(open(CHOSEN)).items():
        done = [a for a in worlds if all(sized(a, t, n) in seen for n in NEW for t in (SMALL, LARGE))]
        middle = {a: [statistics.median(clumps(seen[sized(a, t, n)]) for n in NEW) for t in (SMALL, LARGE)] for a in done}
        again = sorted((a for a in done if passes(*middle[a])), key=lambda a: -middle[a][1])
        print(f"\n{kind}: {len(done)} of {len(worlds)} are played with three new seeds, {len(again)} grow again")
        for a in again:
            r = [seen[sized(a, LARGE, n)]["readings"] for n in NEW if fresh.alive(seen[sized(a, LARGE, n)])]
            say = lambda key: statistics.median(x.get(key) or 0 for x in r)
            print(f"  {middle[a][0]:5.2f} -> {middle[a][1]:5.2f}   agents {say('agents'):6.0f}   links {2 * say('links_per_agent'):5.1f}   in loops {say('in_core'):.2f}   largest hub {say('top_hub'):.3f}   kinds of lives {say('life_kinds'):5.1f}   births {say('births'):.4f}   {a}")


def play(workers):
    fresh.run(first(), workers, STORE, PATIENCE)
    if not os.path.exists(CHOSEN):
        choose()
    fresh.run(second(), workers, STORE, PATIENCE)


if __name__ == "__main__":
    play(int(sys.argv[2]) if len(sys.argv) > 2 else 4) if "play" in sys.argv else read()
