"""The open set `treble`: made-up scores for treble voices in many parts over a piano, each with
what a contemporary choral score of the kind does (docs/quality.md): voices with no names whose
empty staves are hidden, so that systems show one to six of them; an upbeat; heads that are x's
and circled x's; runs of 9, 12 and 35 in the piano; an ottava; tremolos, arpeggios and slides; a
pedal line with no sign; changes of time and tempo. Every note and syllable is drawn by lot: none
is anyone's music.

  treble.py OUT N [SEED]     write OUT/src/tNNN.musicxml, OUT/set.tsv and OUT/divisi.mss

then, with GENDIR=OUT and MUSESCORE set, `measure.py engrave divisi`, and `read divisi` and
`score divisi`."""
import os, random, sys
from xml.sax.saxutils import escape

STEPS = "CDEFGAB"
SYLLABLES = "la lu na mi so ra di vo ka ta sha ne lo".split()
DIV = 5040  # a quarter: divides by 2^4, 5, 7 and 9
TYPES = {4: "whole", 2: "half", 1: "quarter", 0.5: "eighth", 0.25: "16th", 0.125: "32nd"}


def note(step, length, *, chord=False, staff=None, voice=1, rest=False, dots=0, ratio=None,
         head=None, lyric=None, tie="", marks="", stem=None, beam=""):
    """One <note>: `step` counts white keys from C0; `length` in quarters as printed."""
    full = length * (1.5 if dots else 1)
    dur = full * DIV * (ratio[1] / ratio[0] if ratio else 1)
    assert abs(dur - round(dur)) < 1e-6, (length, ratio)
    x = ["<note>"]
    if chord:
        x.append("<chord/>")
    if rest:
        x.append("<rest/>")
    else:
        x.append(f"<pitch><step>{STEPS[step % 7]}</step><octave>{step // 7}</octave></pitch>")
    x.append(f"<duration>{round(dur)}</duration>")
    for t in tie.split():
        x.append(f'<tie type="{t}"/>')
    x.append(f"<voice>{voice}</voice><type>{TYPES[length]}</type>" + "<dot/>" * dots)
    if ratio:
        x.append(f"<time-modification><actual-notes>{ratio[0]}</actual-notes>"
                 f"<normal-notes>{ratio[1]}</normal-notes></time-modification>")
    if stem:
        x.append(f"<stem>{stem}</stem>")
    if head:
        x.append(f"<notehead>{head}</notehead>")
    if staff:
        x.append(f"<staff>{staff}</staff>")
    x.append(beam)
    marks += "".join(f'<tied type="{t}"/>' for t in tie.split())
    if marks:
        x.append(f"<notations>{marks}</notations>")
    if lyric:
        x.append(f"<lyric><syllabic>{lyric[1]}</syllabic><text>{escape(lyric[0])}</text></lyric>")
    return "".join(x) + "</note>"


def bar_rest(beats, staff=None, voice=1):
    s = f"<staff>{staff}</staff>" if staff else ""
    return f'<note><rest measure="yes"/><duration>{beats * DIV}</duration><voice>{voice}</voice>{s}</note>'


def direction(inner, staff=None, place="above"):
    s = f"<staff>{staff}</staff>" if staff else ""
    return f'<direction placement="{place}"><direction-type>{inner}</direction-type>{s}</direction>'


def rhythm(rnd, beats):
    """A bar's lengths, beat by beat: (length, dots)."""
    out, left = [], beats
    while left:
        if left >= 2 and rnd.random() < 0.25:
            out.append((2, 0))
            left -= 2
            continue
        out += rnd.choice([[(1, 0)], [(0.5, 0)] * 2, [(0.5, 0), (0.25, 0), (0.25, 0)], [(0.25, 0)] * 4,
                           [(0.5, 1), (0.25, 0)]])
        left -= 1
    return out


def beams(ls):
    """Each note's beam, by the beat."""
    at, by = 0.0, {}
    for i, (l, d) in enumerate(ls):
        if l < 1:
            by.setdefault(int(at), []).append(i)
        at += l * (1.5 if d else 1)
    out = [""] * len(ls)
    for g in by.values():
        if len(g) > 1:
            for i in g:
                k = "begin" if i == g[0] else "end" if i == g[-1] else "continue"
                out[i] = f'<beam number="1">{k}</beam>'
    return out


def sung(rnd, ls, base, head, slide):
    """One voice's bar on a shared rhythm."""
    out, bs, at = [], beams(ls), base
    for i, (l, d) in enumerate(ls):
        at = max(28, min(39, at + rnd.randint(-2, 2)))
        marks = ""
        if slide == i:
            marks = '<slide type="start" line-type="solid" number="1"/>'
        elif slide is not None and slide == i - 1:
            at = max(28, at - 3)
            marks = '<slide type="stop" line-type="solid" number="1"/>'
        h = None
        if head:
            h = "circle-x" if l >= 2 else "x"
        out.append(note(at, l, dots=d, head=h, marks=marks, beam=bs[i],
                        lyric=(rnd.choice(SYLLABLES), "single")))
    return "".join(out), at


def run(rnd, n, normal, length, low, staff, voice):
    """A run of n equal notes in a tuplet."""
    out, step = [], low
    for i in range(n):
        k = "begin" if i == 0 else "end" if i == n - 1 else "continue"
        mk = f'<tuplet type="{"start" if i == 0 else "stop"}" bracket="yes"/>' if i in (0, n - 1) else ""
        bm = f'<beam number="1">{k}</beam>' + "".join(
            f'<beam number="{b}">{k}</beam>' for b in ((2, 3) if length == 0.125 else (2,)))
        out.append(note(step, length, ratio=(n, normal), staff=staff, voice=voice, marks=mk, beam=bm))
        step += rnd.choice([1, 2]) if i < n / 2 else -rnd.choice([1, 2])
        step = max(low - 2, min(low + 11, step))
    return "".join(out)


def right_hand(rnd, beats, kind):
    """The piano's upper staff: one bar."""
    if kind == "run":
        n = rnd.choice([9, 12])
        out = run(rnd, n, 8, 0.125, 35, 1, 1)
        for _ in range(beats - 1):
            out += note(rnd.randint(35, 40), 1, staff=1)
        return out
    if kind == "long run" and beats == 4:
        return run(rnd, 35, 32, 0.125, 35, 1, 1)
    out = ""
    for b in range(beats):
        mk = ""
        if kind == "arpeggio" and b == 0:
            mk = "<arpeggiate/>"
        if kind == "tremolo" and b == 0:
            mk = '<ornaments><tremolo type="single">3</tremolo></ornaments>'
        low = rnd.randint(33, 37)
        for k, up in enumerate((0, 2, 4)):
            out += note(low + up, 1, chord=k > 0, staff=1, marks=mk if k == 0 or "arp" in mk else "")
    return out


def left_hand(rnd, beats):
    out = ""
    for _ in range(beats):
        low = rnd.randint(15, 20)
        for i, up in enumerate((0, 4)):
            k = "begin" if i == 0 else "end"
            out += note(low + up, 0.5, staff=2, voice=5, beam=f'<beam number="1">{k}</beam>')
    return out


def score(rnd):
    voices = rnd.choice([4, 5, 6])
    nbars = rnd.randint(28, 40)
    parts = [[] for _ in range(voices + 1)]
    upbeat = rnd.random() < 0.5
    beats, shown, left_in_block = 4, voices, 0
    base = [37 - 2 * v for v in range(voices)]
    ottava = pedal = False
    first = True
    for b in range(nbars):
        size = 1 if b == 0 and upbeat else None
        new_time = b == 0
        if b and rnd.random() < 0.12:
            beats, new_time = rnd.choice([t for t in (2, 3, 4) if t != beats]), True
        if left_in_block == 0:
            # the first block shows every voice; after it, any number of them from the top
            shown = voices if first else rnd.randint(0, voices)
            left_in_block, first = rnd.choice([3, 4, 6]), False
        left_in_block -= 1
        n = size or beats
        ls = rhythm(rnd, n)
        head = rnd.random() < 0.15
        slide = None
        if not head and rnd.random() < 0.15:
            can = [i for i in range(len(ls) - 1) if ls[i][0] >= 1]
            slide = can[0] if can else None
        open_ = f'<measure number="{b if upbeat else b + 1}"' + (' implicit="yes"' if size else "") + ">"
        time = f"<time><beats>{beats}</beats><beat-type>4</beat-type></time>" if new_time else ""
        tempo = ""
        if b == 0 or rnd.random() < 0.08:
            t = rnd.randint(56, 96)
            tempo = ('<direction placement="above"><direction-type><metronome><beat-unit>quarter</beat-unit>'
                     f"<per-minute>{t}</per-minute></metronome></direction-type>" f'<sound tempo="{t}"/></direction>')
        for v in range(voices):
            at = ""
            if b == 0:
                at = (f"<attributes><divisions>{DIV}</divisions><key><fifths>0</fifths></key>{time}"
                      "<clef><sign>G</sign><line>2</line></clef></attributes>")
            elif time:
                at = f"<attributes>{time}</attributes>"
            if v < shown:
                text, base[v] = sung(rnd, ls, base[v], head and v >= voices - 2, slide)
            else:
                text = bar_rest(n)
            dyn = ""
            if v < shown and rnd.random() < 0.1:
                dyn = direction(f"<dynamics><{rnd.choice(['p', 'mp', 'mf', 'f'])}/></dynamics>")
            parts[v].append(open_ + at + (tempo if v == 0 else "") + dyn + text + "</measure>")
        at = ""
        if b == 0:
            at = (f"<attributes><divisions>{DIV}</divisions><key><fifths>0</fifths></key>{time}<staves>2</staves>"
                  '<clef number="1"><sign>G</sign><line>2</line></clef>'
                  '<clef number="2"><sign>F</sign><line>4</line></clef></attributes>')
        elif time:
            at = f"<attributes>{time}</attributes>"
        pre = post = ""
        if not ottava and rnd.random() < 0.15 and b < nbars - 2:
            pre += direction('<octave-shift type="down" size="8"/>', 1)
            ottava = True
        elif ottava and (rnd.random() < 0.4 or b == nbars - 1):
            post += direction('<octave-shift type="stop" size="8"/>', 1)
            ottava = False
        if not pedal and rnd.random() < 0.2 and b < nbars - 1:
            pre += direction('<pedal type="start" line="yes" sign="no"/>', 2, "below")
            pedal = True
        elif pedal:
            post += direction('<pedal type="stop" line="yes" sign="no"/>', 2, "below")
            pedal = False
        kind = rnd.choice(["chords"] * 5 + ["run", "run", "long run", "arpeggio", "tremolo"]) if not size else "chords"
        parts[voices].append(open_ + at + pre + right_hand(rnd, n, kind) + post
                             + f"<backup><duration>{n * DIV}</duration></backup>"
                             + left_hand(rnd, n) + "</measure>")
    lst = '<part-group type="start" number="1"><group-symbol>bracket</group-symbol></part-group>'
    for v in range(voices):
        lst += f'<score-part id="P{v + 1}"><part-name print-object="no"></part-name></score-part>'
    lst += '<part-group type="stop" number="1"/>'
    lst += f'<score-part id="P{voices + 1}"><part-name print-object="no"></part-name></score-part>'
    body = "".join(f'<part id="P{i + 1}">{"".join(p)}</part>' for i, p in enumerate(parts))
    return ('<?xml version="1.0" encoding="UTF-8"?><score-partwise version="4.0">'
            f"<part-list>{lst}</part-list>{body}</score-partwise>")


STYLE = """<?xml version="1.0" encoding="UTF-8"?>
<museScore version="4.00">
  <Style>
    <hideEmptyStaves>1</hideEmptyStaves>
    <dontHideStavesInFirstSystem>0</dontHideStavesInFirstSystem>
    <hideInstrumentNameIfOneInstrument>1</hideInstrumentNameIfOneInstrument>
    <firstSystemInstNameVisibility>2</firstSystemInstNameVisibility>
    <subsSystemInstNameVisibility>2</subsSystemInstNameVisibility>
  </Style>
</museScore>
"""


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    out, n = sys.argv[1], int(sys.argv[2])
    rnd = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    os.makedirs(os.path.join(out, "src"), exist_ok=True)
    with open(os.path.join(out, "divisi.mss"), "w", encoding="utf-8", newline="\n") as f:
        f.write(STYLE)
    with open(os.path.join(out, "set.tsv"), "w", encoding="utf-8", newline="\n") as t:
        for i in range(1, n + 1):
            with open(os.path.join(out, "src", f"t{i:03}.musicxml"), "w", encoding="utf-8", newline="\n") as f:
                f.write(score(rnd))
            t.write(f"t{i:03}\ttreble\tt{i:03}.musicxml\n")


if __name__ == "__main__":
    main()
