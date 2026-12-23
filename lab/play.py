"""Plays the queue: four worlds at a time, at the lowest priority.

    python3.12 lab/play.py            until the queue is empty, then waits for more
    python3.12 lab/play.py once       until the queue is empty
"""
import json, signal, subprocess, sys, threading, time
import atlas

WORKERS = 4
LONGEST = 600  # seconds of processor time, so that a busy computer does not decide which worlds count. A world that needs longer is marked, never played on
PATIENCE = 6 * LONGEST  # seconds on the clock, whatever else the computer does


def take(db):
    db.execute("begin immediate")
    row = db.execute("select * from runs where state='waiting' order by rank, id limit 1").fetchone()
    if row:
        db.execute("update runs set state='playing', started=? where id=?", (time.time(), row["id"]))
    db.execute("commit")
    return row


def play(db, row):
    try:
        out = subprocess.run(["nice", "-n", "19", "prlimit", f"--cpu={LONGEST}:{LONGEST + 5}", atlas.GOL2, "run", row["address"], str(row["steps"])],
                             capture_output=True, text=True, timeout=PATIENCE)
        late = out.returncode == -signal.SIGXCPU
    except subprocess.TimeoutExpired:
        late = True
    if late:
        db.execute("update runs set state='too long', ended=? where id=?", (time.time(), row["id"]))
        return
    lines = [json.loads(line) for line in out.stdout.splitlines()]
    if out.returncode or not lines or "end" not in lines[-1]:
        db.execute("update runs set state='failed', ended=?, ending=? where id=?", (time.time(), out.stderr[-500:], row["id"]))
        return
    looks, end = lines[:-1], lines[-1]
    db.execute("begin immediate")
    db.executemany("insert or replace into looks values(?,?,?)",
                   [(row["id"], look["step"], json.dumps(look["readings"])) for look in looks])
    db.execute("update runs set state='done', ended=?, seconds=?, step=?, ending=?, fingerprint=?, readings=? where id=?",
               (time.time(), end["seconds"], end["step"], end["end"], end["state"], json.dumps(looks[-1]["readings"]), row["id"]))
    db.execute("commit")


def worker(once):
    db = atlas.connect()
    while True:
        row = None if atlas.switch(db, "paused") == "1" else take(db)
        if row:
            play(db, row)
        elif once:
            return
        else:
            time.sleep(2)


if __name__ == "__main__":
    # Whatever was being played when the lab last stopped starts again.
    atlas.connect().execute("update runs set state='waiting' where state='playing'")
    threads = [threading.Thread(target=worker, args=("once" in sys.argv,)) for _ in range(WORKERS)]
    [t.start() for t in threads]
    [t.join() for t in threads]
