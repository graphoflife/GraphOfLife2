"""The database of every run: address, seed and readings. Worlds are replayed, not stored."""
import json, os, sqlite3, time
import number

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2 = f"{ROOT}/engine/target/release/gol2"
PATH = f"{ROOT}/atlas/atlas.db"

SCHEMA = """
create table if not exists runs(
  id integer primary key, address text not null, law text not null, tokens integer not null, seed integer not null,
  steps integer not null, branch text not null, why text not null, rank real not null default 0,
  state text not null default 'waiting', added real, started real, ended real,
  seconds real, step integer, ending text, fingerprint text, readings text,
  unique(address, steps));
create index if not exists by_state on runs(state, rank);
create index if not exists by_branch on runs(branch, law);
create table if not exists looks(run integer, step integer, readings text, primary key(run, step));
create table if not exists switches(name text primary key, value text);
create table if not exists votes(id integer primary key, at real not null, said text not null);
"""


def connect():
    os.makedirs(os.path.dirname(PATH), exist_ok=True)
    db = sqlite3.connect(PATH, timeout=30, isolation_level=None)
    db.row_factory = sqlite3.Row
    db.execute("pragma journal_mode=wal")
    db.executescript(SCHEMA)
    return db


def ask(db, address, steps, branch, why, rank=0.0):
    """Puts a run in the queue, once. Lower ranks go first."""
    # The law column holds the law and what stands beside it. A trial or another start is kept beside a law, never mixed with it.
    address = number.name(address)
    parts = number.read(address)
    db.execute("insert or ignore into runs(address,law,tokens,seed,steps,branch,why,rank,added) values(?,?,?,?,?,?,?,?,?)",
               (address, number.law(address), int(parts["T"]), int(parts["S"]), steps, branch, why, rank, time.time()))


def switch(db, name, default=""):
    row = db.execute("select value from switches where name=?", (name,)).fetchone()
    return row[0] if row else default


def set_switch(db, name, value):
    db.execute("insert into switches values(?,?) on conflict(name) do update set value=excluded.value", (name, str(value)))


def votes(db):
    """What the author preferred on the page Compare, in order."""
    return [json.loads(r["said"]) for r in db.execute("select said from votes order by id")]


def finished(db, branch):
    """The finished runs of a branch, readings read in."""
    for row in db.execute("select * from runs where branch=? and state='done'", (branch,)):
        yield {**dict(row), "readings": json.loads(row["readings"])}
