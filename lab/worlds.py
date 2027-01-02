"""The worlds of the new engine: a queue, a player and a database. The runs of the old engine stay in atlas/atlas.db as an archive.

    python3.12 lab/worlds.py                       how many wait, play and are done
    python3.12 lab/worlds.py first                 puts the first set in the queue: the examples, the interesting worlds, and 1,000 drawn by chance
    python3.12 lab/worlds.py play [WORKERS] [once] [runs] [quick|new] plays the queue at the lowest priority. `once`: until it is empty. `runs`: without the search for
                                                   cousins. `quick`: of the old runs only those that took less than a minute are played again. `new`: none is

Every world that is played belongs here, whatever it is played for, since the Atlas shows what stands here. An experiment either puts its worlds in the queue
with `ask`, or plays them itself and hands over what `life run` or `life watch` said with `keep`. What earlier experiments kept elsewhere: lab/everything.py.

A world is its number. The same number gives the same world, so runs are replayed and never stored. A living world has two sets of numbers: `readings` and
`shape` are its last look, `mean` and `mean_shape` its means over the second half of its steps. The Atlas shows the means. Runs from before 2 January 2027 had
none, so living ones are played again for them, and the state at the end must be the same as the first time.
"""
import json, os, signal, sqlite3, subprocess, sys, threading, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LIFE = os.environ.get("LIFE") or f"{ROOT}/engine/target/release/life"
# One database for all copies of the project on this computer.
PATH = f"{ROOT.split('/.claude/')[0]}/atlas/worlds.db"
LONGEST = 600  # seconds of processor time, so that a busy computer does not decide which worlds count
ROUNDS = 200  # how long a cousin is searched for

SCHEMA = """
create table if not exists runs(
  id integer primary key, world text not null, law text not null, tokens integer not null, seed text not null,
  steps integer not null, branch text not null, why text not null, rank real not null default 0,
  large text not null, lines integer not null,
  state text not null default 'waiting', added real, started real, ended real,
  seconds real, step integer, ending text, fingerprint text, ms real, settled integer, readings text, shape text,
  mean text, mean_shape text, longest real,
  unique(world, steps));
create index if not exists by_state on runs(state, rank);
create index if not exists by_branch on runs(branch, law);
create table if not exists looks(run integer, step integer, readings text, shape text, primary key(run, step));
create table if not exists cousins(run integer primary key, number text, distance real, twin real, chance real, verdict text, rounds integer);
create table if not exists switches(name text primary key, value text);
create table if not exists interesting(id integer primary key, number text not null, step integer not null, remark text not null, time real not null);
"""


def connect():
    os.makedirs(os.path.dirname(PATH), exist_ok=True)
    db = sqlite3.connect(f"file:{PATH}", timeout=30, isolation_level=None, uri=True)
    db.row_factory = sqlite3.Row
    db.execute("pragma journal_mode=wal")
    db.executescript(SCHEMA)
    for name, kind in {"mean": "text", "mean_shape": "text", "longest": "real"}.items():
        if name not in {r["name"] for r in db.execute("pragma table_info(runs)")}: db.execute(f"alter table runs add column {name} {kind}")
    # Choices and remarks made while the old engine had the only database move over, once.
    old = f"{os.path.dirname(PATH)}/atlas.db"
    if switch(db, "moved") != "1" and os.path.exists(old):
        db.execute("attach ? as old", (f"file:{old}?mode=ro",))
        there = {r[0] for r in db.execute("select name from old.sqlite_master where type='table'")}
        for table in {"switches", "interesting"} & there: db.execute(f"insert or ignore into main.{table} select * from old.{table}")
        db.execute("detach old")
        set_switch(db, "moved", 1)
    return db


def life(*args, text=None):
    return subprocess.run([LIFE, *map(str, args)], input=text, capture_output=True, text=True, check=True).stdout.splitlines()


def facts(worlds):
    """Of each world, whatever way it was written: its number, its answers to the large questions, and its lines of code."""
    out = [l.split("\t") for l in life("facts", text="\n".join(worlds) + "\n")]
    if wrong := [f[0] for f in out if len(f) != 3]: raise ValueError(wrong[0])
    return [(n, large, int(lines)) for n, large, lines in out]


def drawn(count, luck, limits=""):
    """Worlds by chance, as the button "Random world" draws them. Each has its own seed."""
    return life("any", limits, count, luck)


def ask(db, worlds, steps, branch, why, rank=0.0, longest=None, state="waiting"):
    """Puts worlds in the queue, each once. Lower ranks go first. The law is the number without tokens and seed. `longest`: seconds, if it may take longer than others."""
    for n, large, lines in facts(worlds) if worlds else []:
        *law, tokens, seed = n.split("-")
        assert tokens[0] == "T" and seed[0] == "S", n
        db.execute("insert or ignore into runs(world,law,tokens,seed,steps,branch,why,rank,added,large,lines,longest,state) values(?,?,?,?,?,?,?,?,?,?,?,?,?)", (n, "-".join(law), int(tokens[1:]), seed[1:], steps, branch, why, rank, time.time(), large, lines, longest, state))


def switch(db, name, default=""):
    row = db.execute("select value from switches where name=?", (name,)).fetchone()
    return row[0] if row else default


def set_switch(db, name, value):
    db.execute("insert into switches values(?,?) on conflict(name) do update set value=excluded.value", (name, str(value)))


def run(world, steps, longest=LONGEST):
    """Plays one world. Gives its looks and its last line, or None and why not."""
    try:
        out = subprocess.run(["nice", "-n", "19", "prlimit", f"--cpu={int(longest)}:{int(longest) + 5}", LIFE, "run", world, str(steps)], capture_output=True, text=True, timeout=6 * longest)
    except subprocess.TimeoutExpired:
        return None, "too long"
    if out.returncode == -signal.SIGXCPU: return None, "too long"
    lines = [json.loads(l) for l in out.stdout.splitlines()]
    if out.returncode or not lines or "end" not in lines[-1]: return None, "failed: " + out.stderr[-300:]
    return lines[:-1], lines[-1]


def take(db):
    db.execute("begin immediate")
    row = db.execute("select * from runs where state='waiting' order by rank, id limit 1").fetchone()
    if row: db.execute("update runs set state='playing', started=? where id=?", (time.time(), row["id"]))
    db.execute("commit")
    return row


def play(db, row):
    looks, end = run(row["world"], row["steps"], row["longest"] or LONGEST)
    if looks is None: db.execute("update runs set state=?, ending=?, ended=? where id=?", (end.split(":")[0], end, time.time(), row["id"]))
    else: written(db, row["id"], looks, end)


def means(end):
    """What a run says of its means. Only a world that lived as long as asked has some."""
    return [json.dumps(end[k]) if k in end else None for k in ("mean", "mean_shape")]


def written(db, run, looks, end):
    db.execute("begin immediate")
    db.executemany("insert or replace into looks values(?,?,?,?)", [(run, l["step"], json.dumps(l["readings"]), json.dumps(l["shape"])) for l in looks])
    db.execute("update runs set state='done', ended=?, seconds=?, step=?, ending=?, fingerprint=?, ms=?, settled=?, readings=?, shape=?, mean=?, mean_shape=? where id=?",
               (time.time(), end["seconds"], end["step"], end["end"], end["state"], end["ms"], end["settled"], json.dumps(looks[-1]["readings"]), json.dumps(looks[-1]["shape"]), *means(end), run))
    db.execute("commit")


def keep(db, world, steps, branch, why, looks, end):
    """A world that an experiment played itself: the lines of `life run` or `life watch`, as `run` gives them. One that stands here already stays as it is."""
    ask(db, [world], steps, branch, why, 1000, state="handed over")
    if row := db.execute("select id from runs where world=? and steps=? and state='handed over'", (end["address"], steps)).fetchone(): written(db, row["id"], looks, end)


def again(db, longest):
    """Plays one living world once more for its means, if it took less than so many seconds. False: all of these have theirs."""
    db.execute("begin immediate")
    row = db.execute("select * from runs where state='done' and ending='asked' and mean is null and seconds<? order by seconds, id limit 1", (longest,)).fetchone()
    if row: db.execute("update runs set mean='' where id=?", (row["id"],))
    db.execute("commit")
    if not row: return False
    looks, end = run(row["world"], row["steps"], 4 * (row["longest"] or LONGEST))
    same = looks is not None and end["state"] == row["fingerprint"]
    if not same: print(f"{row['world']} was not the same again: {end if looks is None else end['state']}", file=sys.stderr, flush=True)
    db.execute("update runs set mean=?, mean_shape=? where id=?", (*(means(end) if same else ("{}", "{}")), row["id"]))
    return True


def cousin(db):
    """The graph of 3DWorldGen that looks most like a world that lives, for one world that has none yet. False: nothing to do.
    The searches for spaces (branch T) tried thousands of worlds that are nearly the same, and are left out."""
    db.execute("begin immediate")
    row = db.execute("select id, world, step from runs where state='done' and ending='asked' and branch not like 'T%' and id not in (select run from cousins) order by rank, id limit 1").fetchone()
    if row: db.execute("insert into cousins(run, rounds) values(?, 0)", (row["id"],))
    db.execute("commit")
    if not row: return False
    out = subprocess.run(["nice", "-n", "19", LIFE, "cousin", row["world"], str(row["step"]), str(ROUNDS)], capture_output=True, text=True)
    found = json.loads(out.stdout) if out.returncode == 0 else {}
    # The mark "seeds" is how far two seeds of the generator are apart, "random" how far a network of chance is.
    db.execute("update cousins set number=?, distance=?, twin=?, chance=?, verdict=?, rounds=? where run=?",
               (found.get("best"), found.get("distance"), found.get("twin"), found.get("random"), found.get("cousin", "too small"), ROUNDS, row["id"]))
    return True


def worker(once, runs, longest):
    db = connect()
    while True:
        row = None if switch(db, "paused") == "1" else take(db)
        if row: play(db, row)
        elif switch(db, "paused") != "1" and again(db, longest): pass
        elif not runs and switch(db, "paused") != "1" and cousin(db): pass
        elif once: return
        else: time.sleep(2)


def first(db):
    """The first set. Drawn worlds are asked with one hidden layer at most, else they would mostly show how slow large brains are."""
    import carry
    ask(db, [l.split("\t")[2] for l in life("examples")], 1024, "U", "an example of the page World", 0)
    ask(db, [carry.carry(w["world"])[0] for w in json.load(open(f"{ROOT}/lab/interesting.json"))], 1024, "U", "marked as interesting, carried over from the old engine", 1)
    ask(db, drawn(1000, 2028, "layers=8|16|32"), 1024, "U", "drawn by chance from all settings", 2)


if __name__ == "__main__":
    db, args = connect(), sys.argv[1:]
    if args[:1] == ["first"]: first(db)
    if args[:1] == ["play"]:
        # Whatever was being played when the lab last stopped starts again.
        db.execute("update runs set state='waiting' where state='playing'")
        db.execute("delete from cousins where rounds=0")
        db.execute("update runs set mean=null where mean=''")
        many = next((int(a) for a in args[1:] if a.isdigit()), 4)
        threads = [threading.Thread(target=worker, args=("once" in args, "runs" in args, 0 if "new" in args else 60 if "quick" in args else 1e9)) for _ in range(many)]
        [t.start() for t in threads]
        [t.join() for t in threads]
    print(", ".join(f"{r[1]} {r[0]}" for r in db.execute("select state, count(*) from runs group by state")) or "nothing asked yet")
