"""Numbers keep their meaning: replays recorded worlds and compares their fingerprints.

    python3.12 tests/replay.py 200 [atlas.db] [16384]     so many worlds of up to so many tokens, picked by chance
"""
import os, sqlite3, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2 = os.environ.get("GOL2", f"{ROOT}/engine/target/release/gol2")


def same(row):
    address, step, state = row
    out = subprocess.run(["nice", "-n", "19", GOL2, "state", address, str(step)], capture_output=True, text=True, check=True).stdout
    return out.strip() == state or address


if __name__ == "__main__":
    path = sys.argv[2] if len(sys.argv) > 2 else f"{ROOT}/atlas/atlas.db"
    db = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
    rows = db.execute("select address, step, fingerprint from runs where state='done' and tokens<=? order by random() limit ?", (int(sys.argv[3]) if len(sys.argv) > 3 else 16384, int(sys.argv[1]))).fetchall()
    with ThreadPoolExecutor(3) as pool:
        wrong = [r for r in pool.map(same, rows) if r is not True]
    print(f"{len(rows) - len(wrong)} of {len(rows)} worlds are the same as recorded", *wrong, sep="\n")
    sys.exit(bool(wrong))
