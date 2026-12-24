"""The database of every run: address, seed and readings. Worlds are replayed, not stored."""
import json, os, sqlite3, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2 = f"{ROOT}/engine/target/release/gol2"
PATH = f"{ROOT}/atlas/atlas.db"

LETTERS = "abcehilnvqp"  # as in engine/src/law.rs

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
    law = address.split("-")[0]
    parts = {p[0]: p[1:] for p in address.split("-")[1:]}
    # A trial takes a law apart. It is kept beside the law, never mixed with it.
    law += f"-d{parts['d']}" if "d" in parts else ""
    # So is another start.
    law += f"-f{parts['f']}" if "f" in parts else ""
    # And two kinds of mind in one world.
    law += f"-r{parts['r']}" if "r" in parts else ""
    # And another rate at which tokens wear off, where food runs.
    law += f"-w{parts['w']}" if "w" in parts else ""
    # And how often agents of different pieces meet.
    law += f"-j{parts['j']}" if "j" in parts else ""
    # And up to how many agents a piece dies that breaks off.
    law += f"-k{parts['k']}" if "k" in parts else ""
    # And two trades that feed each other.
    law += f"-y{parts['y']}" if "y" in parts else ""
    # And the rules of the older projects, each named by a letter.
    law += "".join(f"-{x}{parts[x]}" for x in LETTERS if x in parts)
    db.execute("insert or ignore into runs(address,law,tokens,seed,steps,branch,why,rank,added) values(?,?,?,?,?,?,?,?,?)",
               (address, law, int(parts["t"]), int(parts["s"]), steps, branch, why, rank, time.time()))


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
