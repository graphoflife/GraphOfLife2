"""The worlds of the new engine: a queue, a player and a database. The runs of the old engine stay in atlas/atlas.db as an archive.

    python3.12 lab/worlds.py                       how many wait, play and are done
    python3.12 lab/worlds.py first                 puts the first set in the queue: the examples, the interesting worlds, and 1,000 drawn by chance
    python3.12 lab/worlds.py play [WORKERS] [once] plays the queue at the lowest priority. `once`: until it is empty

A world is its number. The same number gives the same world, so runs are replayed and never stored.
"""
import json, os, signal, sqlite3, subprocess, sys, threading, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LIFE = os.environ.get("LIFE") or f"{ROOT}/engine/target/release/life"
# One database for all copies of the project on this computer.
PATH = f"{ROOT.split('/.claude/')[0]}/atlas/worlds.db"
LONGEST = 600  # seconds of processor time, so that a busy computer does not decide which worlds count
PATIENCE = 6 * LONGEST  # seconds on the clock

SCHEMA = """
create table if not exists runs(
  id integer primary key, world text not null, law text not null, tokens integer not null, seed text not null,
  steps integer not null, branch text not null, why text not null, rank real not null default 0,
  state text not null default 'waiting', added real, started real, ended real,
  seconds real, step integer, ending text, fingerprint text, lines integer, ms real, settled integer, readings text, shape text,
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
    db = sqlite3.connect(PATH, timeout=30, isolation_level=None)
    db.row_factory = sqlite3.Row
    db.execute("pragma journal_mode=wal")
    db.executescript(SCHEMA)
    return db


def life(*args, text=None):
    return subprocess.run([LIFE, *map(str, args)], input=text, capture_output=True, text=True, check=True).stdout.splitlines()


def names(worlds):
    """The number of each world, whatever way it was written. None: no world."""
    return [None if n.startswith("no world") else n for n in life("names", text="\n".join(worlds) + "\n")]


def drawn(count, luck, limits=""):
    """Worlds by chance, as the button "Random world" draws them. Each has its own seed."""
    return life("any", limits, count, luck)


def ask(db, worlds, steps, branch, why, rank=0.0):
    """Puts worlds in the queue, each once. Lower ranks go first. The law is the number without tokens and seed."""
    for n in names(worlds):
        if n is None: raise ValueError("one of these is no world")
        *law, tokens, seed = n.split("-")
        assert tokens[0] == "T" and seed[0] == "S", n
        db.execute("insert or ignore into runs(world,law,tokens,seed,steps,branch,why,rank,added) values(?,?,?,?,?,?,?,?,?)", (n, "-".join(law), int(tokens[1:]), seed[1:], steps, branch, why, rank, time.time()))


def switch(db, name, default=""):
    row = db.execute("select value from switches where name=?", (name,)).fetchone()
    return row[0] if row else default


def set_switch(db, name, value):
    db.execute("insert into switches values(?,?) on conflict(name) do update set value=excluded.value", (name, str(value)))


def run(world, steps):
    """Plays one world. Gives its looks and its last line, or None and why not."""
    try:
        out = subprocess.run(["nice", "-n", "19", "prlimit", f"--cpu={LONGEST}:{LONGEST + 5}", LIFE, "run", world, str(steps)], capture_output=True, text=True, timeout=PATIENCE)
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
    looks, end = run(row["world"], row["steps"])
    if looks is None:
        db.execute("update runs set state=?, ending=?, ended=? where id=?", (end.split(":")[0], end, time.time(), row["id"]))
        return
    db.execute("begin immediate")
    db.executemany("insert or replace into looks values(?,?,?,?)", [(row["id"], l["step"], json.dumps(l["readings"]), json.dumps(l["shape"])) for l in looks])
    db.execute("update runs set state='done', ended=?, seconds=?, step=?, ending=?, fingerprint=?, lines=?, ms=?, settled=?, readings=?, shape=? where id=?",
               (time.time(), end["seconds"], end["step"], end["end"], end["state"], end["lines"], end["ms"], end["settled"], json.dumps(looks[-1]["readings"]), json.dumps(looks[-1]["shape"]), row["id"]))
    db.execute("commit")


def worker(once):
    db = connect()
    while True:
        row = None if switch(db, "paused") == "1" else take(db)
        if row: play(db, row)
        elif once: return
        else: time.sleep(2)


def first(db):
    """The first set. Drawn worlds are asked with one hidden layer at most, else they would mostly show how slow large brains are."""
    import carry
    ask(db, [l.split("\t")[2] for l in life("examples")], 1024, "start", "an example of the page World", 0)
    ask(db, [carry.carry(w["world"])[0] for w in json.load(open(f"{ROOT}/lab/interesting.json"))], 1024, "start", "marked as interesting, carried over from the old engine", 1)
    ask(db, drawn(1000, 2027, "layers=8|16|32"), 1024, "start", "drawn by chance from all settings", 2)


if __name__ == "__main__":
    db, args = connect(), sys.argv[1:]
    if args[:1] == ["first"]: first(db)
    if args[:1] == ["play"]:
        # Whatever was being played when the lab last stopped starts again.
        db.execute("update runs set state='waiting' where state='playing'")
        many = next((int(a) for a in args[1:] if a.isdigit()), 4)
        threads = [threading.Thread(target=worker, args=("once" in args,)) for _ in range(many)]
        [t.start() for t in threads]
        [t.join() for t in threads]
    print(", ".join(f"{r[1]} {r[0]}" for r in db.execute("select state, count(*) from runs group by state")) or "nothing asked yet")
