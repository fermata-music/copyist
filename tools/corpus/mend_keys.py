"""Mend an answer key where it contradicts itself, never where a reading contradicts it.

  mend_keys.py KEY.musicxml OUT.musicxml [--incipit]

An editor's MusicXML is the key to a page, and its program can write it wrong. What is mended is what
the file itself says is wrong, so that no reader's answer is ever copied into a key:

  chords      the notes of one stem last alike. Sibelius's export leaves the dot or the tuplet off all
              but a chord's first note; each takes the first's length and dots, and its own tuplet's
  tuplets     a note of a tuplet whose length was rounded (170 and 171 of 256) has its exact one: the
              file's divisions are multiplied until every one is whole
  --incipit   the first measure is the incipit before the music (an old clef, no bar of the page's),
              a rest alone in every part: it goes, and what it set is set by the bar after it. Asked
              for by name, after looking at the page.

It prints each measure it changed and what it did there, for the corpus's record. Only the lengths, dots
and the measure named are changed: the rest of the file is the editor's, byte for byte."""
import re, sys
from fractions import Fraction as F
from math import lcm

TYPES = {"long": 16, "breve": 8, "whole": 4, "half": 2, "quarter": 1, "eighth": F(1, 2), "16th": F(1, 4),
         "32nd": F(1, 8), "64th": F(1, 16)}


def text(el, tag):
    m = re.search(rf"<{tag}\b[^>]*>\s*([^<]*?)\s*</{tag}>", el)
    return m and m.group(1)


def ratio(note):
    a, n = text(note, "actual-notes"), text(note, "normal-notes")
    return F(int(n), int(a)) if a and n else F(1)


def printed(note):
    """A note's length as its value, dots and tuplet say; None where it says none."""
    t = TYPES.get(text(note, "type"))
    if t is None or "<grace" in note or 'measure="yes"' in note:
        return None
    k = len(re.findall(r"<dot\b", note))
    return F(t) * (2 - F(1, 2 ** k)) * ratio(note)


def set_duration(el, value):
    return re.sub(r"(<duration>\s*)[^<]*?(\s*</duration>)", rf"\g<1>{value}\g<2>", el, count=1)


def main(path, out, incipit):
    raw = open(path, "rb").read().decode("utf-8")
    said = []
    exact = lcm(1, *(ratio(n).denominator for n in re.findall(r"<note\b.*?</note>", raw, re.S)))
    exact = exact if exact > 1 else 1

    def part(pm):
        body, pid, div = pm.group(0), pm.group(1), [1]
        if incipit:
            ms = re.findall(r"[ \t]*<measure\b.*?</measure>\r?\n?", body, re.S)
            first, second = ms[0], ms[1]
            notes = re.findall(r"<note\b.*?</note>", first, re.S)
            assert len(notes) == 1 and "<rest" in notes[0], "the first measure is no incipit"
            a = re.search(r"<attributes>.*?</attributes>", first, re.S).group(0)
            b = re.search(r"<attributes>.*?</attributes>", second, re.S).group(0)
            for tag in ("key", "time"):
                new = re.search(rf"<{tag}\b.*?</{tag}>", b, re.S)
                if new:
                    now = new.group(0).replace(' print-object="no"', "")
                    a = re.sub(rf"<{tag}\b.*?</{tag}>", lambda _: now, a, count=1, flags=re.S)
            body = body.replace(first, "", 1).replace(second, second.replace(b, a, 1), 1)
            said.append(f"{pid}\tthe incipit before the music is no bar")

        def measure(mm):
            m, number, lead = mm.group(0), mm.group(1), [None]

            def element(em):
                el = em.group(0)
                if el.startswith("<divisions"):
                    div[0] = int(text(el, "divisions"))
                    return f"<divisions>{div[0] * exact}</divisions>"
                if "<grace" in el or not text(el, "duration"):
                    return el
                was = F(int(text(el, "duration")), div[0])
                length = was
                if el.startswith("<note"):
                    says = printed(el)
                    if "<chord" in el and lead[0] is not None:
                        length, dots = lead[0]
                        mine = len(re.findall(r"<dot\b", el))
                        if abs(length - was) > F(1, 50):
                            said.append(f"{pid}\t{number}\ta chord's note {float(was):g} long is "
                                        f"{float(length):g}, as its stem's")
                        if mine < dots:
                            el = re.sub(r"(</type>)", r"\1" + "<dot />" * (dots - mine), el, count=1)
                    else:
                        # (a tuplet's own length, where the file's is it rounded)
                        if says is not None and ratio(el) != 1 and abs(says - was) < F(1, 50):
                            length = says
                        lead[0] = (length, len(re.findall(r"<dot\b", el)))
                value = length * div[0] * exact
                assert value.denominator == 1, (pid, number, length)
                return set_duration(el, int(value))

            return re.sub(r"<divisions\b.*?</divisions>|<(note|backup|forward)\b.*?</\1>", element, m,
                          flags=re.S)

        return re.sub(r'<measure\b[^>]*?\bnumber="([^"]*)".*?</measure>', measure, body, flags=re.S)

    made = re.sub(r'<part id="([^"]*)".*?</part>', part, raw, flags=re.S)
    open(out, "wb").write(made.encode("utf-8"))
    print("\n".join(said))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], "--incipit" in sys.argv)
