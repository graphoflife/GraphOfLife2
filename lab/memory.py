"""N8: do rules that remember the last game beat rules that do not? The first project's own question (G-E85), in its own algorithm.

    python3.12 lab/memory.py play [workers]   grows each world, deals it the 200 rules written by hand, and plays on
    python3.12 lab/memory.py                  reads what there is

Twelve sets of rules, as the first project drew them for its third round. One line for each deal goes to notebook/data/memory.jsonl.
"""
import json, os, statistics, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
from again import numbers

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2 = os.environ.get("GOL2", f"{HERE}/engine/target/release/gol2")
STORE = f"{HERE}/notebook/data/memory.jsonl"
NAMES = open(f"{HERE}/engine/src/world/hands.txt").read().split()
TOKENS, GROW, STEPS, SEEDS = 30000, 500, 500, range(501, 504)
WORLDS = {
    "91": "message_amount=8,message_prepass=off,self_message=largest,hidden_activation=tanh,hidden_layers=50-50-50-50,mutation_sparsity=0.3,n_nodes=600,allow_revolutions=off,allow_gifting=on,mix_at_birth=on,mix_mates=parents,redistribution=newborns,link_search=jump",
    "41": "message_amount=16,random_input_amount=2,hidden_activation=tanh,hidden_layers=16-16-16,mutation_sparsity=0.05,n_nodes=150,contest=lottery,allow_revolutions=off,allow_handover=off,allow_gifting=on,mend_on_death=on,mix_at_birth=on,mix_mates=parents,mate_pays=on,redistribution=parents,link_search=jump,link_steering=looking,link_consent=forced,valence=4,link_token=on",
    "19": "random_input_amount=10,self_message=largest,hidden_activation=tanh,hidden_layers=32-32-32-32-32,contest=lottery,allow_revolutions=off,mutate_on_replication=on,mend_on_death=on,redistribution=children,link_search=reach,link_steering=looking,link_token=on,link_upkeep=paid_or_used",
    "51": "message_amount=8,hidden_activation=tanh,hidden_layers=50-50-50,n_nodes=600,allow_handover=off,allow_gifting=on,mutate_on_replication=on,redistribution=children,link_search=walk,link_steering=looking,link_consent=forced,valence=16,link_token=on,link_upkeep=paid_or_used,upkeep_to=estate",
    "47": "random_input_amount=10,hidden_activation=tanh,hidden_layers=50-50-50-50-50,mutation_sparsity=0.05,n_nodes=150,contest=lottery,allow_revolutions=off,allow_gifting=on,redistribution=local,link_search=jump",
    "63": "message_amount=16,random_input_amount=2,hidden_activation=tanh,hidden_layers=32-32-32-32,mutation_probability=0.4,n_nodes=150,contest=lottery,allow_revolutions=off,redistribution=poorest,link_search=reach,link_steering=looking,link_upkeep=paid_only",
    "56": "random_input_amount=10,message_prepass=off,hidden_activation=tanh,hidden_layers=16-16-16-16-16,mutation_noise_std=0.1,n_nodes=150,contest=lottery,allow_revolutions=off,allow_gifting=on,mend_on_death=on,mix_at_birth=on,mix_mates=parents,mate_pays=on,redistribution=children,link_search=reach,link_steering=looking,valence=4",
    "65": "message_amount=16,random_input_amount=10,self_message=largest,hidden_activation=tanh,hidden_layers=50-50-50,contest=lottery,allow_revolutions=off,mutate_on_replication=on,mix_at_birth=on,mix_mates=parents,redistribution=local,link_search=reach,link_steering=looking,link_consent=forced,link_token=on,link_upkeep=paid_or_used,upkeep_to=estate",
    "83": "message_amount=16,random_input_amount=2,hidden_activation=tanh,hidden_layers=50-50-50,mutation_probability=0.4,n_nodes=150,contest=lottery,allow_revolutions=off,allow_gifting=on,mutate_on_replication=on,mend_on_death=on,mix_at_birth=on,mix_mates=parents,mate_pays=on,redistribution=children,valence=4,link_token=on,link_upkeep=paid_or_used,upkeep_to=estate",
    "21": "message_amount=16,self_message=largest,hidden_activation=tanh,hidden_layers=50-50-50-50-50,n_nodes=600,allow_revolutions=off,redistribution=newborns,link_search=reach,link_steering=looking,link_consent=forced,link_token=on,link_upkeep=paid_only",
    "85": "message_amount=4,message_prepass=off,hidden_activation=tanh,hidden_layers=16-16-16-16-16,mutation_probability=0.8,mutation_noise_std=0.4,allow_revolutions=off,mutate_on_replication=on,redistribution=poorest,link_search=walk,link_steering=looking,link_token=on,link_upkeep=paid_or_used,upkeep_to=estate",
    "66": "message_amount=4,self_message=largest,hidden_activation=tanh,hidden_layers=32-32-32-32,contest=lottery,allow_revolutions=off,mend_on_death=on,redistribution=newborns,link_search=reach,link_consent=forced,link_upkeep=paid_only",
}


def recipe(world, seed):
    return f"B1,{WORLDS[world]},total_tokens={TOKENS},seed={seed}"


def rows():
    return [json.loads(l) for l in open(STORE)] if os.path.exists(STORE) else []


def play(workers):
    have, lock = {(r["world"], r["seed"]) for r in rows()}, threading.Lock()

    def one(job):
        world, seed = job
        address = numbers([recipe(world, seed)])[0]
        out = subprocess.run(["nice", "-n", "19", GOL2, "first-dealt", address, str(GROW), str(STEPS), "50"], capture_output=True, text=True)
        if out.returncode:
            print(job, out.stderr[-600:], file=sys.stderr, flush=True)
            return
        *looks, end = [json.loads(x) for x in out.stdout.splitlines()]
        with lock, open(STORE, "a") as f:
            f.write(json.dumps({"world": world, "address": address, "seed": seed, **end, "looks": looks}) + "\n")
    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, [(w, s) for s in SEEDS for w in WORLDS if (w, s) not in have]))


def share(look, of):
    """The share of the agents that play one of these rules. A world without agents counts as 0."""
    return sum(look["rules"][k] for k in of) / look["agents"] if look["agents"] else 0.0


def read():
    memory, part = range(100, 200), lambda at, word: [k for k, n in enumerate(NAMES) if n.split("/")[at] == word]
    dealt = [r for r in rows() if r["looks"]]
    print(f"{len(dealt)} deals of {len(rows())} played; in the others the world died before the rules were dealt")
    print("\nworld   deals   agents when dealt   at the end   rules left   held by rules that remember (each deal)")
    ends = {}
    for w in WORLDS:
        if v := [r for r in dealt if r["world"] == w]:
            ends[w] = [share(r["looks"][-1], memory) for r in v]
            m = lambda f: statistics.median(f(r) for r in v)
            print(f"{w:>5}   {len(v)}   {m(lambda r: r['grown']):12,.0f}   {m(lambda r: r['looks'][-1]['agents']):14,.0f}   {m(lambda r: sum(n > 0 for n in r['looks'][-1]['rules'])):9.0f}      {statistics.mean(ends[w]):.2f}  ({', '.join(f'{x:.2f}' for x in ends[w])})")
    every = [x for v in ends.values() for x in v]
    if every:
        print(f"\nRules that remember hold {statistics.mean(every):.2f} of the agents over all deals, and more than half in {sum(statistics.mean(v) > 0.5 for v in ends.values())} of {len(ends)} worlds")
        for at, what, words in ((0, "when a child is born", ("never", "least", "half-above-median", "third-above-all")),
                                (2, "where it stakes", ("home", "weakest", "richest-takeable", "spread", "cautious", "echo", "grudge", "forgive", "stay-or-shift", "bully"))):
            print(f"\n{what:<24} dealt   at the end")
            for word in words:
                print(f"  {word:<22} {len(part(at, word)) / 200:.2f}    {statistics.mean(share(r['looks'][-1], part(at, word)) for r in dealt):.2f}")


if __name__ == "__main__":
    play(int(sys.argv[2]) if len(sys.argv) > 2 else 4) if "play" in sys.argv else read()
