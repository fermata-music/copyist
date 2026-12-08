"""What a change to the PDF reader does to every set, told against another reader (the one built
from main): which readings differ, and how the counts move. For a change that is meant to move
readings, where same.py can only say DIFFERENT: a pull request is read against main, each of
several pull requests alone and then all together.

  against.py GOLDEN BASE_READER [SET ...]

GOLDEN is same.py's (its sets.tsv names the sets); BASE_READER is the other reader's read_pdf
(cargo build --release -p fm-vector --example read_pdf, in a worktree at main). This tree's reader
is built first. Every set (or those named) is read by both into a folder of its own under
target/against, and for each set it says:

  the readings that differ, by file name (the time a reading took is left out, as in same.py);
  where the set has keys (back/), both readers' counts of staves' bars right, wrong, unread and
  the rest, and each score whose counts differ, with both rows.

It prints names and counts and nothing of a score, so it may be run on the kept-back sets. A
kept-back score that moves is reproduced on the working set or in a test before it is looked at.
It ends SAME where no reading differs and DIFFERENT otherwise; DIFFERENT is not a failure here,
it is what there is to explain.
"""
import os, shutil, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import same

REPO = same.REPO
MEASURE = os.path.join(REPO, "tools", "measure", "measure.py")
COUNTS = ["right", "wrong", "unread", "refused", "miscounted", "misaligned"]


def read(gendir, out, reader):
    os.makedirs(out)
    env = {"GENDIR": gendir, "GENOUT": out, "READER": reader}
    r = same.run([sys.executable, MEASURE, "read"], env=env, capture=True)
    if b"WARNING" in r.stdout or r.returncode != 0:
        # (Windows held the new reader back: once more)
        same.run([sys.executable, MEASURE, "read"], env=env, capture=True)
    return dict(l.split("\t") for l in same.manifest(os.path.join(out, "out")))


def score(gendir, out):
    """The set's counts and each score's row (score.tsv: name, kind, outcome, counts)."""
    env = {"GENDIR": gendir, "GENOUT": out}
    text = same.run([sys.executable, MEASURE, "score"], env=env, capture=True).stdout.decode("utf-8", "replace")
    counts = {}
    for l in text.splitlines():
        w = l.split()
        if len(w) >= 2 and w[0] in COUNTS and w[1].isdigit():
            counts[w[0]] = int(w[1])
    rows = {l.split("\t")[0]: "\t".join(l.split("\t")[2:]) for l in same.lines_of(os.path.join(out, "score.tsv"))}
    return counts, rows


def main():
    args = sys.argv[1:]
    if len(args) < 2:
        sys.exit(__doc__)
    golden, base = os.path.abspath(args[0]), os.path.abspath(args[1])
    if not os.path.exists(base):
        sys.exit(f"no reader at {base}")
    r = same.run(["cargo", "build", "--release", "-p", "fm-vector", "--example", "read_pdf"])
    if r.returncode != 0:
        sys.exit("this tree's reader does not build")
    mine = os.path.join(REPO, "target", "release", "examples", "read_pdf" + same.EXE)
    work = os.path.join(REPO, "target", "against")
    shutil.rmtree(work, ignore_errors=True)
    differs = False
    for name, gendir, kind in same.sets(golden):
        if args[2:] and name not in args[2:]:
            continue
        a = read(gendir, os.path.join(work, "base", name), base)
        b = read(gendir, os.path.join(work, "this", name), mine)
        changed = sorted(n for n in set(a) | set(b) if a.get(n) != b.get(n))
        print(f"{name} ({kind}): {len(changed)} of {len(set(a) | set(b))} files differ" + (": " + " ".join(changed) if changed else ""), flush=True)
        differs = differs or bool(changed)
        back = os.path.join(gendir, "back")
        if not changed or not os.path.isdir(back) or not os.listdir(back):
            continue
        (ca, ra), (cb, rb) = (score(gendir, os.path.join(work, w, name)) for w in ("base", "this"))
        print("  staves' bars  " + "  ".join(f"{c} {ca.get(c, 0)} -> {cb.get(c, 0)}" for c in COUNTS if ca.get(c, 0) or cb.get(c, 0)))
        for n in sorted(set(ra) | set(rb)):
            if ra.get(n) != rb.get(n):
                print(f"  {n}  base: {ra.get(n, 'none')}  |  this: {rb.get(n, 'none')}")
    print("DIFFERENT" if differs else "SAME")


if __name__ == "__main__":
    main()
