"""The number of a world, taken apart and put together. The engine knows the names, this only asks it.

`C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1`: a capital letter asks a question, what stands behind it is the answer, and a small letter behind a capital is a detail.
Pieces may be put behind a number in any order, and what comes later counts: name("C3D2-X2-T4096-S1" + "-Rf32" + "-S7").
"""
import functools, os, re, subprocess, threading

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOL2 = os.environ.get("GOL2", f"{ROOT}/engine/target/release/gol2")
QUESTIONS = "CDFPBHXLK"  # those of the law. How many answers each has is said by the engine
ORDER, FIRST = "CDFPBHXLKMRITS", "CBXLMRITS"  # as in engine/src/names.rs, and the letters behind a dash
_asked, _lock = {}, threading.Lock()


@functools.lru_cache(None)
def fits(text):
    """The one number of a world that is written in pieces or in words, or nothing if there is no such world."""
    with _lock:
        if "engine" not in _asked:
            _asked["engine"] = subprocess.Popen([GOL2, "names"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        engine = _asked["engine"]
        engine.stdin.write(text + "\n")
        engine.stdin.flush()
        said = engine.stdout.readline().strip()
    _asked["why"] = said
    return None if said.startswith("no world") or not said else said


def name(text):
    """The same, where there must be a world."""
    found = fits(text)
    assert found, f"{text}: {_asked['why']}"
    return found


@functools.lru_cache(None)
def read(number):
    """Every letter of a number with its answer: {"C": "3", "Ci": "1.5", ...}. Not to be changed."""
    out, capital = {}, ""
    for letter, value in re.findall(r"([A-Za-z])([\d.:]*)", number):
        capital = letter if letter.isupper() else capital
        if value:
            out[letter if letter.isupper() else capital + letter] = value
    return out


def write(parts):
    """And back, in the order in which the engine writes them."""
    out, last = [], ""
    for capital in ORDER:
        mine = {at: v for at, v in parts.items() if at[0] == capital}
        if mine:
            out.append(("" if last and capital not in FIRST else "-") + capital + mine.pop(capital, "") + "".join(at[1:] + v for at, v in sorted(mine.items())))
            last = capital
    return "".join(out)[1:]


@functools.lru_cache(None)
def law(number):
    """What is left of a world without its tokens, its seed, the size of its minds, their mistakes and the game: the law, and what stands beside it."""
    full = name(number)
    return write({at: v for at, v in read(full).items() if at not in ("T", "S", "M", "Mu", "Cg")})


def digit(number, question):
    """The answer to a question. What has no meaning in a world counts as 0."""
    return read(number).get(question, "0")


@functools.lru_cache(None)
def nine(number):
    """The nine answers of a law in a row, to count with."""
    return "".join(digit(number, q) for q in QUESTIONS)


@functools.lru_cache(None)
def bare(number):
    """Only the nine answers, without any detail."""
    return law("-".join(q + read(number)[q] for q in QUESTIONS if q in read(number)))


def beside(number, *names):
    """Which of these details a world has."""
    return [at for at in names if at in read(number)]


TRIALS = ("Xt", "Mr", "Xj", "Xk", "Cy", "Cw")  # trials, two kinds of mind, other rates and trades: not a law as it is


def change(number, **answers):
    """The law with other answers. What had no meaning before counts as 0."""
    old = read(number)
    return law(write({q: str(answers.get(q, old.get(q, "0"))) for q in QUESTIONS}) + "".join(f"-{at[0]}{at[1:]}{v}" for at, v in old.items() if at not in QUESTIONS and at not in ("M", "Mu", "T", "S")))
