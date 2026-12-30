"""Plays worlds twice: in the new engine, and as the Python program that the engine writes for them
(`life program NUMBER`). Both must end with the same agents, tokens and links, to the last one.

    /usr/bin/python3.12 tests/life_program.py [worlds] [from which draw on]

The worlds are drawn by chance from all settings (`life draw`). First come those that are needed so that every
answer of every menu is played once, then others. LIFE names another engine than engine/target/release/life."""
import ast
import json
import os
import subprocess
import sys
import tempfile
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

LIFE = os.environ.get("LIFE") or str(Path(__file__).parent.parent / "engine/target/release/life")
WORKERS = 3
DRAWS = 700  # so many worlds are looked at to find those with a rare answer


def life(*args, text=None):
    return subprocess.run([LIFE, *map(str, args)], input=text, capture_output=True, text=True, check=True).stdout


def small(k, number):
    """The same world, small enough for Python. Now and then it begins with very few."""
    wish = f"{number};tokens={(200, 300, 450)[k % 3]}"
    return wish + (";founders=3;ring=2" if k % 23 == 0 else ";founders=32" if k % 23 == 1 else ";founders=100" if k % 23 == 2 else "")


def size(told):
    """How many steps and tokens Python can play in short time: nets with real numbers are slow."""
    told = {name: s["word"] for name, s in told.items() if not s["idle"]}
    nets = {told.get("minds"), told.get("rival")} & {"net", "brain"} and told.get("at_random") == "no"
    if not nets:
        # Where a thousand tokens come in each step, the world is soon large.
        return 10 if told.get("new_tokens") == "1000" else 24, None
    wide = sum(map(int, told["layers"].split(".")))
    return (6, 100) if wide > 100 else (12, 200) if told.get("digits") == "real" else (16, None)


def unread(text):
    """What a program writes down or takes in but never reads: that would be a rule that is off but left a trace."""
    tree = ast.parse(text)
    read, written = set(), set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Name):
            (read if isinstance(node.ctx, ast.Load) else written).add(node.id)
        elif isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            written.add(node.name)
        elif isinstance(node, ast.Attribute):
            read.add(node.attr)
        elif isinstance(node, ast.alias):
            written.add(node.asname or node.name)
    bad = sorted(written - read - {"__init__"})
    # Names in a tuple are there to be taken apart, so only those that stand alone count, and state that is only written.
    alone = {n.targets[0].id for n in ast.walk(tree) if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name)}
    defined = {n.name for n in ast.walk(tree) if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    imported = {a.name for n in ast.walk(tree) if isinstance(n, (ast.Import, ast.ImportFrom)) for a in n.names}
    out = [name for name in bad if name in alone | defined | imported]
    # State: every use of a name is an assignment into it, `state[a] = ...`.
    stored = Counter(n.value.id for n in ast.walk(tree) if isinstance(n, ast.Subscript) and isinstance(n.ctx, ast.Store) and isinstance(n.value, ast.Name))
    uses = Counter(n.id for n in ast.walk(tree) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load))
    out += [name for name, n in stored.items() if uses[name] == n]
    # Parameters that a function never reads. All minds are asked in the same way, so theirs may be idle.
    for f in tree.body:
        if isinstance(f, ast.FunctionDef) and "between" not in f.name:
            inside = {n.id for n in ast.walk(f) if isinstance(n, ast.Name)}
            out += [f"{f.name}({a.arg})" for a in f.args.args if a.arg not in inside and a.arg != "self"]
    return out


def play(world):
    """What is wrong with the program of this world, how long Python took, and how many agents lived at the end."""
    number, steps, folder = world
    file = Path(folder) / f"{abs(hash(number))}.py"
    try:
        text = life("program", number)
        file.write_text(text)
        start = time.time()
        run = subprocess.run([sys.executable, file, str(steps), "--state"], capture_output=True, text=True, timeout=300)
        spent = time.time() - start
        if run.returncode:
            return number, "it broke down: " + run.stderr.strip()[-600:], spent, 0
        mine = [line for line in run.stdout.splitlines() if not line.startswith("step ")]
        theirs = life("whole", number, steps).splitlines()
        why = ""
        if mine != theirs:
            # The first step after which they differ says which rule to look at.
            first = next((s for s in range(steps + 1) if [x for x in subprocess.run([sys.executable, file, str(s), "--state"], capture_output=True, text=True).stdout.splitlines() if not x.startswith("step ")] != life("whole", number, s).splitlines()), "?")
            why = f"other agents, tokens or links after step {first}: {len(mine)} agents in place of {len(theirs)}"
        idle = unread(text)
        wide = [line for line in text.splitlines()[1:] if len(line) > 125]
        return number, why or (f"never read: {idle}" if idle else "") or (f"a line is too long: {wide[0]}" if wide else ""), spent, len(theirs)
    except Exception as e:
        return number, f"{type(e).__name__}: {str(e)[-300:]} {getattr(e, 'stderr', '')}", 0, 0


def main():
    many = int(sys.argv[1]) if len(sys.argv) > 1 else 330
    start = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    began = time.time()
    draws = life("draw", start, max(DRAWS, many)).split()
    numbers = life("names", text="\n".join(small(k, n) for k, n in enumerate(draws))).splitlines()
    numbers = [n for n in numbers if not n.startswith("no world")]
    with ThreadPoolExecutor(WORKERS) as pool:
        told = dict(zip(numbers, pool.map(lambda n: json.loads(life("settings", n)), numbers)))
    # What each world plays: a pair for every setting that means something there, and for every phase.
    has = {n: {(name, s["is"]) for name, s in t.items() if not s["idle"] and name not in ("order", "seed", "tokens")} | {("phase", c) for c in t["order"]["is"] if c.isalpha()} for n, t in told.items()}
    table = json.loads(life("all-settings"))
    answers = {(s["name"], a["code"]): a["word"] for s in table for a in s["answers"]} | {("phase", c): c for c in "ifgcbnudm"}
    amounts = {(s["name"], o) for s in table for o in s["offers"] if s["name"] not in ("tokens", "layers") and not s["answers"]}
    chosen, open_, rest = [], set(answers) | amounts, list(has)
    while open_:
        best = max(rest, key=lambda n: len(has[n] & open_))
        if not has[best] & open_:
            break
        chosen.append(best)
        rest.remove(best)
        open_ -= has[best]
    chosen += rest[:max(many - len(chosen), 0)]
    played = set().union(*(has[n] for n in chosen))
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(WORKERS) as pool:
        worlds = []
        for n in chosen:
            steps, tokens = size(told[n])
            worlds.append((life("names", text=f"{n};tokens={tokens};ring=2").strip() if tokens else n, steps, folder))
        worlds = [w for w in worlds if not w[0].startswith("no world")]
        results = list(pool.map(play, worlds))
    wrong = [(n, why) for n, why, _, _ in results if why]
    for n, why in wrong[:int(os.environ.get("SHOW", 5))]:
        print(f"{n}\n   {why}")
    missed = sorted(f"{name}={answers[name, code]}" for name, code in set(answers) - played)
    print(f"{len(results)} worlds, {len(results) - len(wrong)} the same in Python and in the engine, {sum(alive > 1 for *_, alive in results)} alive at the end")
    print(f"answers played: {len(set(answers) & played)} of {len(answers)}" + (f", missed: {', '.join(missed)}" if missed else ""))
    print("amounts of the menus that were not played:", ", ".join(f"{a}={b}" for a, b in sorted(amounts - played)) or "none")
    print(f"slowest: {max((s, n) for n, _, s, _ in results)}; {time.time() - began:.0f} seconds")
    sys.exit(bool(wrong or missed))


main()
