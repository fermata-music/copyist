"""The open set `ficta`: made-up vocal scores with signs printed over their notes (musica ficta: an
editor's sharp, flat or natural above the staff, which is that one note's and no later one's), and the
signs over notes that are not (docs/quality.md). Every note and syllable is drawn by lot: none is anyone's.

  ficta.py OUT N [SEED]   with MUSESCORE set, write OUT/back/fNNN.musicxml (the keys), OUT/pdf/fNNN.pdf,
                          OUT/set.tsv (id, kind) and OUT/signs.tsv (id, part, bar, what stands over a note)

then, with GENDIR=OUT, `measure.py read` and `measure.py score`.

Kinds, in turn: `text` the sign as a staff text in the music font, at the notes' size; `small` the same, at
two thirds; `moved` the note's own sign, dragged over the staff; `close` a text, over two voices on a staff,
the upper one's; `not` no ficta: a trill, a turn or a mordent with a sign of its own, a sign in parentheses,
a chord symbol, a figured bass's sign under the lowest staff. In every kind but `not` the altered note is
often sung again in its bar, unaltered."""
import json, os, random, re, subprocess, sys

STEPS = "CDEFGAB"
SYL = "la lu na mi so ra di vo ka ta sha ne lo".split()
SHARPS, FLATS = "FCGDAEB", "BEADGCF"
TYPE = {1: "eighth", 2: "quarter", 4: "half", 8: "whole"}
NAME = {1: "sharp", -1: "flat", 0: "natural"}
SYM = {1: "accidentalSharp", -1: "accidentalFlat", 0: "accidentalNatural"}
CLEFS = {"treble": ("G", 2, 0, 29, 38), "treble8": ("G", 2, -1, 22, 31), "bass": ("F", 4, 0, 17, 26)}
TOP = {"treble": 38, "treble8": 31, "bass": 26}  # the top line: white keys from C0
KINDS = ["text", "small", "moved", "close", "not"]


def in_key(step, fifths):
    s = STEPS[step % 7]
    return 1 if s in SHARPS[:max(fifths, 0)] else -1 if s in FLATS[:max(-fifths, 0)] else 0


def pitch(step, alter):
    a = f"<alter>{alter}</alter>" if alter else ""
    return f"<pitch><step>{STEPS[step % 7]}</step>{a}<octave>{step // 7}</octave></pitch>"


def words(text, place="above"):
    return (f'<direction placement="{place}"><direction-type><words>{text}</words></direction-type>'
            "</direction>")


def voice(rng, kind, fifths, low, high, bars, number, signs, where, stem="", lowest=False):
    """One voice's bars as (for MuseScore, for the key), and its signs in `signs`."""
    drawn, keys, at = [], [], rng.randint(low + 2, high - 2)
    for b in range(1, bars + 1):
        left, d, k, state, due = 8, "", "", {}, None
        want = b % 2 == 0 or rng.random() < 0.3
        while left:
            length = rng.choice([n for n in (1, 2, 2, 2, 4) if n <= left])
            if length == 1 and left % 2 == 0:
                length = 2 if left >= 2 else 1
            at = max(low, min(high, at + rng.choice([-2, -1, -1, 1, 1, 2])))
            step, over = (due, None) if due is not None else (at, None)
            due = None
            alter = in_key(step, fifths)
            lyric = "" if number > 1 else f"<lyric><syllabic>single</syllabic><text>{rng.choice(SYL)}</text></lyric>"
            before = after = mark = ""
            if want and length >= 2 and kind != "none":
                want = False
                if kind == "not":
                    what = rng.choice(["trill", "turn", "mordent", "parens", "harmony"] + ["figure"] * 2 * lowest)
                    a = rng.choice([1, -1, 0])
                    if what in ("trill", "turn", "mordent"):
                        el = {"trill": "trill-mark", "turn": "turn", "mordent": "inverted-mordent"}[what]
                        mark = (f"<notations><ornaments><{el}/><accidental-mark placement=\"above\">{NAME[a]}"
                                "</accidental-mark></ornaments></notations>")
                    elif what == "harmony":
                        before = (f"<harmony><root><root-step>{rng.choice(STEPS)}</root-step><root-alter>{a or 1}"
                                  "</root-alter></root><kind>major</kind></harmony>")
                    else:
                        before = words(f"@{what}{a}", "below" if what == "figure" else "above")
                    signs.append((*where, b, what))
                else:
                    over = rng.choice([a for a in (1, 0, -1) if a != alter and abs(a - alter) == 1])
                    signs.append((*where, b, kind + " " + NAME[over]))
                    before = words(f"@{kind}{over}")
                    # (the same note again, unaltered: the sign was the other's alone)
                    due = step if left > length and rng.random() < 0.6 else None
            sounds = alter if over is None else over
            tail = f"<duration>{length}</duration><voice>{number}</voice><type>{TYPE[length]}</type>"
            stems = f"<stem>{stem}</stem>" if stem else ""
            # (MuseScore draws a sign where the pitch is not the bar's so far: the ficta's is hidden or
            # moved, and the one it would draw at the note after is none the page has)
            d += before + f"<note>{pitch(step, sounds)}{tail}{stems}{mark}{lyric}</note>"
            k += f"<note>{pitch(step, sounds)}{tail}{stems}{lyric}</note>"
            left -= length
        drawn.append(d)
        keys.append(k)
    return drawn, keys


def score(rng, kind, name, signs):
    fifths, bars = rng.randint(-3, 3), 12
    clefs = rng.sample(["treble", "treble8", "bass"], rng.choice([2, 3]))
    clefs.sort(key=["treble", "treble8", "bass"].index)
    out = []
    parts = []
    for n, clef in enumerate(clefs, 1):
        low, high = CLEFS[clef][3:]
        if kind == "close":
            a = voice(rng, kind, fifths, low + 5, high + 1, bars, 1, signs, (name, n), "up")
            b = voice(rng, "none", fifths, low - 3, low + 3, bars, 2, signs, (name, n), "down")
        else:
            a = voice(rng, kind, fifths, low - 1, high + 1, bars, 1, signs, (name, n), lowest=n == len(clefs))
            b = None
        parts.append((clef, a, b))
    for which in (0, 1):
        x = ['<?xml version="1.0" encoding="UTF-8"?><score-partwise version="4.0"><part-list>']
        x += [f'<score-part id="P{n}"><part-name>Voice {n}</part-name></score-part>' for n in range(1, len(parts) + 1)]
        x.append("</part-list>")
        for n, (clef, a, b) in enumerate(parts, 1):
            sign, line, octave = CLEFS[clef][:3]
            x.append(f'<part id="P{n}">')
            for i in range(bars):
                x.append(f'<measure number="{i + 1}">')
                if i == 0:
                    change = f"<clef-octave-change>{octave}</clef-octave-change>" if octave else ""
                    x.append(f"<attributes><divisions>2</divisions><key><fifths>{fifths}</fifths></key><time><beats>4"
                             f"</beats><beat-type>4</beat-type></time><clef><sign>{sign}</sign><line>{line}</line>"
                             f"{change}</clef></attributes>")
                x.append(a[which][i])
                if b:
                    x.append("<backup><duration>8</duration></backup>" + b[which][i])
                x.append("</measure>")
            x.append("</part>")
        x.append("</score-partwise>")
        out.append("".join(x))
    return out


def signed(mscx, kind):
    """MuseScore's file with the marks (`@text1`) made signs over their notes, and no sign drawn beside a
    note of these scores (none has one of its own)."""
    def chord(part, top):
        ahead = [None]

        def piece(m):
            el = m.group(0)
            if el.startswith("<StaffText"):
                t = re.search(r"<text>.*?@([a-z]+)(-?\d)", el, re.S)
                what, a = t.group(1), int(t.group(2))
                sym = f"<sym>{SYM[a]}</sym>"
                if what == "moved":
                    ahead[0] = a
                    return ""
                size = {"small": 8, "figure": 9}.get(what, 12)
                text = f"({sym})" if what == "parens" else sym
                return re.sub(r"<text>.*?</text>", f'<size>{size}</size><text>{text}</text>', el, flags=re.S)
            if ahead[0] is not None and "<Note>" in el:
                a, ahead[0] = ahead[0], None
                p, tpc = int(re.search(r"<pitch>(\d+)", el).group(1)), int(re.search(r"<tpc>(-?\d+)", el).group(1))
                letter = "FCGDAEB"[(tpc + 1) % 7]
                step = (p - a) // 12 * 7 - 7 + STEPS.index(letter)
                up = -(2.2 + max(0, (top - step) / 2)) if step <= top else -2.6
                new = (f'<Accidental><role>1</role><subtype>{SYM[a]}</subtype><offset x="1.25" y="{up:g}"/>'
                       "</Accidental>")
                el = re.sub(r"\s*<Accidental>.*?</Accidental>", "", el, flags=re.S)
                return el.replace("<pitch>", new + "<pitch>", 1)
            return re.sub(r"<Accidental>", "<Accidental><visible>0</visible>", el)

        return re.sub(r"<StaffText>.*?</StaffText>|<Chord>.*?</Chord>", piece, part, flags=re.S)

    n = [-1]
    tops = signed.tops

    def staff(m):
        n[0] += 1
        return chord(m.group(0), tops[n[0]])

    head, body = mscx.split("</Part>", 1) if mscx.count("</Part>") == 1 else mscx.rsplit("</Part>", 1)
    return head + "</Part>" + re.sub(r'<Staff id="\d+">.*?</Staff>', staff, body, flags=re.S)


def run(jobs, out):
    path = os.path.join(out, "jobs.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(jobs, f)
    subprocess.run([os.environ["MUSESCORE"], "-j", path], check=False, stdout=subprocess.DEVNULL,
                   stderr=subprocess.DEVNULL)
    os.remove(path)
    gone = [j["out"] for j in jobs if not os.path.exists(j["out"])]
    if gone:
        sys.exit(f"MuseScore made no {gone[:3]} ({len(gone)} in all)")


def main():
    out, n = os.path.abspath(sys.argv[1]), int(sys.argv[2])
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    for d in ("src", "back", "pdf"):
        os.makedirs(os.path.join(out, d), exist_ok=True)
    signs, kinds, tops, names = [], [], {}, [f"f{i:03}" for i in range(n)]
    at = lambda d, i, e: os.path.join(out, d, i + "." + e)
    for i, name in enumerate(names):
        rng = random.Random(f"{seed}/{i}")
        kind = KINDS[i % len(KINDS)]
        drawn, key = score(rng, kind, name, signs)
        kinds.append((name, kind))
        clefs = re.findall(r"<clef><sign>(.)</sign><line>\d</line>(<clef-octave)?", drawn)
        tops[name] = [TOP["bass" if c == "F" else "treble8" if o else "treble"] for c, o in clefs]
        open(at("src", name, "musicxml"), "w", encoding="utf-8").write(drawn)
        open(at("back", name, "musicxml"), "w", encoding="utf-8").write(key)
    run([{"in": at("src", i, "musicxml"), "out": at("src", i, "mscx")} for i in names], out)
    for name, kind in kinds:
        signed.tops = tops[name]
        text = open(at("src", name, "mscx"), encoding="utf-8").read()
        open(at("src", name, "mscx"), "w", encoding="utf-8").write(signed(text, kind))
    run([{"in": at("src", i, "mscx"), "out": at("pdf", i, "pdf")} for i in names], out)
    with open(os.path.join(out, "set.tsv"), "w", encoding="utf-8") as f:
        f.writelines(f"{i}\t{k}\tficta.py {n} {seed}\n" for i, k in kinds)
    with open(os.path.join(out, "signs.tsv"), "w", encoding="utf-8") as f:
        f.writelines("\t".join(map(str, s)) + "\n" for s in signs)
    print(f"{n} scores, {len(signs)} signs")


main()
