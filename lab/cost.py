"""What makes a world slow? Every setting beside two plain worlds, in seconds of computing time for one agent and one step.

    python3.12 lab/cost.py [workers]

The two worlds are drawn from no earlier result: B1, the plain first project with a middle-sized brain, and the same with our smallest net.
One world for each says little about how many agents a setting brings, but much about the time an agent takes. Shown is what takes twice as long
for each agent, or half as long, in worlds with at least 50 agents.
"""
import json, statistics, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import healthy

SIZE, STEPS = "total_tokens=2500,seed=31", 40
STARTS = ["B1,hidden_layers=16", "B1,minds=4"]
EXTRA = {"hidden_layers": ("8", "32", "30-30-30-30-30", "50-45-40-35-30"), "message_amount": (2, 8, 16, 30)}


def cost(world):
    """Computing time, agents at the end, and the time for one agent and one step."""
    code = f"import resource,subprocess,sys;o=subprocess.run(sys.argv[1:],capture_output=True,text=True).stdout;u=resource.getrusage(resource.RUSAGE_CHILDREN);print(u.ru_utime+u.ru_stime);print(o)"
    out = subprocess.run([sys.executable, "-c", code, "nice", "-n", "19", healthy.GOL2, "run", world, str(STEPS)], capture_output=True, text=True).stdout.splitlines()
    seconds, looks = float(out[0]), [json.loads(l) for l in out[1:] if l.startswith("{")]
    agents = [x["readings"]["agents"] for x in looks if "readings" in x]
    done = looks[-1]["step"]
    return seconds, agents[-1] if agents else 0, seconds / max(done, 1) / max(statistics.mean(agents) if agents else 1, 1)


def jobs():
    every = healthy.options() | {"allocation": ["weakest_first", "strongest_first"]}
    for start in STARTS:
        base = healthy.name(f"{start},{SIZE}")
        yield start, "nothing", "", base
        for setting, values in every.items():
            for v in dict.fromkeys([*values, *map(str, EXTRA.get(setting, ()))]):
                if (w := healthy.changed(base, setting, v)) and w != base and (setting in healthy.PARTS or healthy.parts(w) == healthy.parts(base)):
                    yield start, setting, v, w


if __name__ == "__main__":
    todo = list(jobs())
    with ThreadPoolExecutor(int(sys.argv[1]) if len(sys.argv) > 1 else 4) as pool:
        found = list(pool.map(lambda j: (*j[:3], *cost(j[3])), todo))
    for start in STARTS:
        mine = [f for f in found if f[0] == start]
        base = mine[0]
        lives = [f for f in mine[1:] if f[4] >= 50]
        print(f"\n{start}: {base[5] * 1e6:.0f} millionths of a second for an agent and a step. {len(mine) - 1} changes, {len(lives)} of them leave a world with 50 agents:")
        for _, setting, v, seconds, agents, each in sorted(lives, key=lambda f: -f[5]):
            if not 0.5 < each / base[5] < 2: print(f"  {setting + '=' + v:<34} {each / base[5]:5.1f} times as long")
