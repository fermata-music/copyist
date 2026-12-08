"""A kept-back set scored, the one way it is meant to be: counts out, nothing of a score, and a
line in the ledger every time.

  held.py GOLDEN SET            score SET (a set GOLDEN/sets.tsv marks `kept`) with this tree's reader
  held.py GOLDEN --ledger       the ledger so far: every scoring of every kept-back set

A kept-back set tells how the reader does on music it was not made on only while nobody has
looked into it and it has not been scored so often that the work has bent to it. So:

  - the tree must be committed (git status clean): a scoring is of a commit, and says which;
  - a commit is scored on a set once: a second try on the same commit is refused, so a number is
    not drawn again until it pleases;
  - the readings and every table that names a bar's notes are made in a folder of their own and
    deleted before it ends; what is printed and kept is counts: the set's, each program's, and each
    score's by its name (so a score that moved can be named, and reproduced elsewhere);
  - every scoring is a line in GOLDEN/../ledger.tsv (when, the commit, the set, the counts), and
    the ledger is printed with the result: how often the set has been scored is part of the number.
    After WORN scorings (10) it says the set is worn: draw a new one, and let this one be opened.
  - each score's counts are kept in the ledger too, and printed beside those of the scoring
    before: a score whose wrong bars are more than they were is named, and is to be reproduced
    on a set that may be looked into before the change is called sound.

`measure.py score` writes no bar's notes for a set whose folder holds a file `KEPT` whoever
calls it, and same.py compares a kept-back set's readings by their hashes alone.
"""
import collections, datetime, json, os, shutil, subprocess, sys, tempfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "same"))
import same

REPO = same.REPO
MEASURE = os.path.join(REPO, "tools", "measure", "measure.py")
WORN = 10
COUNTS = ["right", "wrong", "unread", "lost"]


def git(*args):
    return subprocess.run(["git", "-C", REPO, *args], capture_output=True, text=True).stdout.strip()


def ledger_of(golden):
    return os.path.join(os.path.dirname(os.path.abspath(golden)), "ledger.tsv")


def show_ledger(path, only=None):
    lines = [l.split("\t") for l in same.lines_of(path)]
    lines = [l for l in lines if only is None or l[2] == only]
    if not lines:
        print("  (never scored)")
    for when, commit, name, all_, *_ in lines:
        c = json.loads(all_)
        given = c["right"] + c["wrong"]
        pct = f"{100 * c['right'] / given:.2f}%" if given else "-"
        print(f"  {when}  {commit[:9]}  {name:10} of the bars given as read {pct} right; "
              f"right {c['right']} wrong {c['wrong']} unread {c['unread']} lost {c['lost']}; refused {c['refused scores']} of {c['scores']}")
    return len(lines)


def main():
    args = sys.argv[1:]
    if len(args) != 2:
        sys.exit(__doc__)
    golden = os.path.abspath(args[0])
    ledger = ledger_of(golden)
    if args[1] == "--ledger":
        show_ledger(ledger)
        return
    name = args[1]
    found = [s for s in same.sets(golden) if s[0] == name]
    if not found:
        sys.exit(f"{name} is not a set of {golden}/sets.tsv")
    _, gendir, kind = found[0]
    if kind != "kept":
        sys.exit(f"{name} is not kept back ({kind}): score it with measure.py")
    if git("status", "--porcelain"):
        sys.exit("the tree has changes that are not committed: a kept-back set is scored on a commit")
    commit = git("rev-parse", "HEAD")
    if any(l.split("\t")[1] == commit and l.split("\t")[2] == name for l in same.lines_of(ledger)):
        sys.exit(f"{name} was scored on {commit[:9]} already (the ledger has it): a commit is scored once")
    if same.run(["cargo", "build", "--release", "-p", "fm-vector", "--example", "read_pdf"]).returncode != 0:
        sys.exit("the reader does not build")
    reader = os.path.join(REPO, "target", "release", "examples", "read_pdf" + same.EXE)
    work = tempfile.mkdtemp(prefix="held-")
    try:
        env = {"GENDIR": gendir, "GENOUT": work, "READER": reader, "FMV_KEPT": "1"}
        same.run([sys.executable, MEASURE, "read"], env=env, capture=True)
        same.run([sys.executable, MEASURE, "score"], env=env, capture=True)
        rows = [l.split("\t") for l in same.lines_of(os.path.join(work, "score.tsv"))]
    finally:
        shutil.rmtree(work, ignore_errors=True)
    if not rows:
        sys.exit("nothing was scored")
    by = collections.defaultdict(collections.Counter)
    for i, program, status, *n in rows:
        for who in ("all", program):
            c = by[who]
            c["scores"] += 1
            c["refused scores"] += status.startswith("refused")
            for k, v in zip(COUNTS, n):
                c[k] += int(v)
    print(f"{name} at {commit[:9]}")
    print(f"  {'program':11} {'scores':>6} {'refused':>7} {'right':>6} {'wrong':>6} {'unread':>6} {'lost':>6}  of the bars given as read, right")
    for who in ["all"] + sorted(k for k in by if k != "all"):
        c = by[who]
        given = c["right"] + c["wrong"]
        print(f"  {who:11} {c['scores']:6} {c['refused scores']:7} {c['right']:6} {c['wrong']:6} {c['unread']:6} {c['lost']:6}  "
              + (f"{100 * c['right'] / given:.2f}%" if given else "-"))
    print("  each score (right, wrong, unread, lost): " + "; ".join(f"{r[0]} {' '.join(r[3:7])}" for r in rows))
    each = {r[0]: [int(v) for v in r[3:7]] for r in rows}
    before = [l.split("\t") for l in same.lines_of(ledger)]
    before = [json.loads(l[5]) for l in before if l[2] == name and len(l) > 5]
    if before:
        was = before[-1]
        moved = [f"{i} {' '.join(map(str, was[i]))} -> {' '.join(map(str, n))}" for i, n in each.items() if i in was and was[i] != n]
        worse = [i for i, n in each.items() if i in was and n[1] > was[i][1]]
        print("  moved since the scoring before: " + ("; ".join(moved) or "none"))
        print("  MORE WRONG BARS THAN BEFORE in: " + ", ".join(worse) if worse else "  no score has more wrong bars than before")
    else:
        print("  (no scoring before this one kept each score's counts: nothing to set these beside)")
    when = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%MZ")
    with open(ledger, "a", encoding="utf-8", newline="\n") as o:
        o.write("\t".join([when, commit, name, json.dumps(by["all"], sort_keys=True),
                           json.dumps({k: v for k, v in by.items() if k != "all"}, sort_keys=True),
                           json.dumps(each, sort_keys=True)]) + "\n")
    print(f"the ledger ({ledger}), {name}:")
    n = show_ledger(ledger, name)
    if n >= WORN:
        print(f"  {name} has been scored {n} times: it is worn. Draw a new kept-back set and open this one.")


if __name__ == "__main__":
    main()
