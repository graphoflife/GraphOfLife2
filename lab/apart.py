"""Branch I, experiment I7: may pieces of the network break off and live on by themselves?

    python3.12 lab/design.py flow-apart   asks for the worlds
    python3.12 lab/apart.py               reads them

Trial 9: links are cut as freely as before, and nobody is dropped. Trial 10: besides, who has no link left meets a stranger.
"""
import statistics
import atlas, forecast, local

RULES = {"pieces live on": "-Xt9", "who is alone meets a stranger": "-Xt10"}
SEEDS, SIZES, STEPS = (1, 2, 3), (4096, 16384), 4096
HOLDS = 0.5  # So large a share of all agents must be in the largest piece.


def address(law, rule, tokens, seed, start):
    return forecast.address(law, tokens, seed, RULES[rule] + start)


def wanted():
    for rule in RULES:
        for law in local.LAWS:
            for start in forecast.STARTS:
                for tokens in SIZES:
                    for seed in SEEDS:
                        yield tokens, address(law, rule, tokens, seed, start), STEPS


def read(db):
    seen = {r["address"]: r["readings"] for r in atlas.finished(db, "I") if r["steps"] == STEPS}
    mid = lambda rows, key: statistics.median(r.get(key, 0) or 0 for r in rows)
    for rule in RULES:
        print(f"\n{rule}\nlaw         tokens   agents   pieces   agents in the largest piece   share   alone   births   food on the ground")
        for law in local.LAWS:
            held = []
            for tokens in SIZES:
                rows = [seen.get(address(law, rule, tokens, s, start)) for start in forecast.STARTS for s in SEEDS]
                if None in rows:
                    print(f"{law}  {tokens:>6,}   not finished")
                    continue
                held += [r["largest_piece"] >= HOLDS for r in rows]
                size = statistics.median(r["largest_piece"] * r["all_agents"] for r in rows)
                print(f"{law}  {tokens:>6,}  {mid(rows, 'all_agents'):7,.0f}  {mid(rows, 'pieces'):7,.0f}   {size:27.0f}   {mid(rows, 'largest_piece'):5.3f}   {mid(rows, 'alone'):5.2f}   {mid(rows, 'births'):.4f}   {mid(rows, 'on_ground'):.2f}")
            if held and all(held):
                print(f"{law}  HOLDS")


if __name__ == "__main__":
    read(atlas.connect())
