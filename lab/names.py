"""Does the number of a world say everything about it? Each world is played twice, from its words and from its number.

    python3.12 lab/names.py [workers]

The worlds: every value of every setting beside seven starts, and the worlds that lab/healthy.py drew. After 40 steps both must have
the same agents, tokens and links. The number must read back as itself, and so must the words that the engine makes of it.
"""
import collections, json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import healthy

SIZE, STEPS = "total_tokens=1500,seed=5", "40"
STARTS = ["B2", "B1,hidden_layers=16,message_amount=8", "C3D2F1P2-B1H3-X2-L2K2-M4", "C4w7F3P2-B0H4-X3-L0K0-M3-R0f32", "B2,contested=food,deaths=largest_piece", "C3D2F1P2-B1H3-X2-L2K2-M4,contested=shares,births=shares,allow_handover=off", "B2,contested=nothing,round=births_only,prune_after=births"]
# Values for the settings lab/healthy.py leaves out, and what goes along with a value.
NUMBERS = healthy.NUMBERS | {"tokens_created_per_phase": (1, 3), "extinction_threshold": (0, 5), "tag_rate": (0.02, 0.3), "brain_bits": (4, 12), "mutation_numbers": (0, 7), "rival": ("none", 0, 1, 4), "trial": range(1, 13), "strangers_meet": (0, 64), "crumbs": (0, 8)}
TOGETHER = healthy.TOGETHER | {"network=fixed": "prune_after=never", "ring_moved=20": "ring_links=4", "strangers_meet=64": "trial=9", "crumbs=8": "trial=9", "source=node": "tokens_created_per_phase=2", "locks=on": "wealth_guard=level", "tag_rate=0.02": "pool=family", "tag_rate=0.3": "pool=family"}


def gol2(*words):
    out = subprocess.run(["nice", "-n", "19", healthy.GOL2, *words], capture_output=True, text=True)
    return out.stdout.strip() if out.returncode == 0 else None


def worlds():
    known = [json.loads(l) for l in gol2("all-settings").splitlines()]
    islands = "islands=on,mutate_on_replication=off"
    for start in STARTS:
        yield None, f"{start},{SIZE}"
        for s in known:
            if s["name"] in ("seed", "total_tokens"):
                continue
            for value in s["words"] or NUMBERS[s["name"]]:
                more = islands if s["name"].startswith("islands_") else TOGETHER.get(f"{s['name']}={value}")
                yield s["name"], f"{start}" + f",{more}" * bool(more) + f",{s['name']}={value},{SIZE}"
    for w in json.load(open(healthy.CHOSEN))["drawn by chance"]:
        yield None, f"{w}-T1500"


def check(job):
    setting, words = job
    number = gol2("name", words)
    if number is None:
        return setting, words, None, "refused"
    if gol2("name", number) != number: return setting, words, number, "the number does not read back"
    if gol2("name", gol2("words", number) or "") != number: return setting, words, number, "its words give another number"
    if not (state := gol2("state", words, STEPS)) or state != gol2("state", number, STEPS): return setting, words, number, "another world"
    return setting, words, number, "same"


if __name__ == "__main__":
    with ThreadPoolExecutor(int(sys.argv[1]) if len(sys.argv) > 1 else 4) as pool:
        found = list(pool.map(check, dict.fromkeys(worlds())))
    print(dict(collections.Counter(f[3] for f in found)), "different numbers:", len({f[2] for f in found} - {None}))
    never = {f[0] for f in found} - {f[0] for f in found if f[3] != "refused"}
    if never: print("never played:", *sorted(never))
    wrong = [f for f in found if f[3] not in ("same", "refused")]
    for _, words, number, why in wrong[:20]: print(f"{why}: {words}\n    {number}")
    sys.exit(bool(wrong or never))
