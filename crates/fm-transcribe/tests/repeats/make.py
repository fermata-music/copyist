"""Synthetic songs for the corpus: repeats whose endings' numbers and the verses at the jump's
target agree or disagree. Invented tunes and words. Writes ID.fmn per case into OUT."""
import os, sys

OUT = sys.argv[1]
os.makedirs(OUT, exist_ok=True)

WORDS = [
    "red kites rise over the long stone wall".split(),
    "soft rain falls on the old mill road".split(),
    "bright lamps glow by the quiet green lane".split(),
    "cold wind sings in the tall dark pines".split(),
]
CHORUS = "oh come and stay with me now".split()

KEYS = {0: ("c", "d", "e", "g", "a"), 2: ("d", "e", "g", "a", "b"), -1: ("c", "d", "f", "g", "a")}
CHORDS = {0: ("<c4 e4 g4>", "c3"), 2: ("<d4 fs4 a4>", "d3"), -1: ("<f4 a4 c5>", "f3")}


def tune(key, beats, k):
    p = KEYS[key]
    return " ".join(f"{p[(k + i) % 5]}5" if (k + i) % 5 < 2 else f"{p[(k + i) % 5]}4"
                    for i in range(beats))


def song(case, title, key, beats, verses, numbers, jump, times=None, words_at_jump=None,
         intro=True):
    """numbers: the two endings' numbers, e.g. ("1,2", "3"); jump: ds, dc or None."""
    q = "/4"
    whole = {4: "/1", 3: "/2."}[beats]
    chord, bass = CHORDS[key]
    lines = [f"title: {title}", "", 'part V "Voice" voice', 'part P "Piano" piano', "",
             f"key {key} major", f"time {beats}/4", "clef V treble", "clef P.1 treble",
             "clef P.2 bass", ""]
    n = 0
    w = 0

    def bar(head, voice, lyrics=(), system=False):
        nonlocal n
        n += 1
        lines.append(f"bar {n}" + (" system" if system else ""))
        lines.extend(head)
        lines.append(f"V: {voice}")
        for v, l in enumerate(lyrics, 1):
            lines.append(f"V lyrics{'' if v == 1 else v}: {l}")
        lines.append(f"P.1: {chord}{whole}")
        lines.append(f"P.2: {bass}{whole}")
        lines.append("")

    if intro and jump != "dc":
        bar([], "R", system=True)
        bar([], "R")
    # the section: four bars of verses
    for k in range(4):
        head = []
        if k == 0:
            if jump != "dc" or intro is False and jump != "dc":
                head.append("barline repeat-start")
            if jump == "ds":
                head.append("jump segno")
        if k == 3 and jump:
            head.append("jump to-coda")
        notes = tune(key, beats, k).split()
        notes[0] += q
        ly = [" ".join(WORDS[v][(w + j) % len(WORDS[v])] for j in range(beats)) for v in range(verses)]
        w += beats
        bar(head, " ".join(notes), ly, system=(k == 0 and n == 0))
    # the chorus: one line of words
    for k in range(2):
        notes = tune(key, beats, 4 + k).split()
        notes[0] += q
        bar([], " ".join(notes), [" ".join(CHORUS[(k * beats + j) % len(CHORUS)] for j in range(beats))])
    # the endings
    first, last = numbers
    end = "barline repeat-end" + (f" times={times}" if times else "")
    notes = tune(key, beats, 1).split()
    notes[0] += q
    bar([f"ending {first}", end], " ".join(notes))
    head = [f"ending {last}"]
    if jump:
        head.append(f"jump {jump}-al-coda")
    else:
        head.append("barline final")
    v = f'{whole.replace("/", "c5/")}' if not words_at_jump else f'^"{words_at_jump}" c5{whole}'
    bar(head, v)
    if jump:
        bar(["jump coda"], f"e5{q} d5 c5" + (" c5" if beats == 4 else ""), [" ".join(CHORUS[j] for j in range(beats))], system=True)
        bar(["barline final"], f"c5{whole}")
    open(os.path.join(OUT, f"{case}.fmn"), "w", encoding="utf-8", newline="\n").write("\n".join(lines))


# the disagreement: the words' count is the answer
song("r01", "Kites Over the Wall", 0, 4, 3, ("1,2", "3"), "ds", times=2)
song("r02", "The Mill Road", 2, 3, 3, ("1,2", "3"), "dc", times=2)
song("r03", "Lamps in the Lane", -1, 4, 4, ("1,2,3", "4"), "ds", times=3)
# the page names the verse after the jump: the numbers stand
song("r04", "Pines in the Wind", 0, 3, 3, ("1,2", "3"), "ds", words_at_jump="(sing verse 1)")
# no disagreement
song("r05", "Three Times Round", 2, 4, 3, ("1,2", "3"), None)
song("r06", "Two Verses Home", -1, 4, 2, ("1", "2"), "ds")
song("r07", "The Third After the Sign", 0, 4, 3, ("1", "2"), "ds")
print("written")
