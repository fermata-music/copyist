"""Generated answer keys: MusicXML scores engraved to PDF by MuseScore, read back by the PDF reader,
and compared with what MuseScore engraved, one staff's bar at a time (docs/pdf-import.md, "Measured").

  measure.py pick N SEED     choose N scores from FMV_SOURCES into the set's src/, write its set.tsv
  measure.py engrave [STYLE] MuseScore: src/* -> pdf/*.pdf, and back/*.musicxml (the key: the score
                             as MuseScore took it in and engraved it)
  measure.py read [STYLE]    the reader on every PDF -> out/ID.fmn, ID.musicxml and ID.log
  measure.py score [STYLE]   compare, print the measure, write score.tsv and wrong.tsv; then the
                             marks that are not notes (marks.py: pedal, dynamics, hairpins, slurs,
                             ties, articulations, fermatas, ornaments, chord symbols, lyrics, clefs,
                             ottavas and more, and the staff each is on), written to marks.tsv,
                             marks-scores.tsv and marks-wrong.tsv
  measure.py marks [STYLE]   the marks' table alone

With STYLE the set is engraved with the MuseScore style file STYLE.mss (looked for in the set's
folder, then in tools/measure/styles: another music font, spacing, page and staff size), into
pdf-STYLE/ and back-STYLE/, read into out-STYLE/ and scored into score-STYLE.tsv and
wrong-STYLE.tsv: the same scores as another engraver's hand would set them. styles.py puts the
styles' scores side by side.

From the environment:
  MUSESCORE     MuseScore 4's executable (to engrave)
  FMV_SOURCES   folders of .mxl/.musicxml to pick from, separated by the path separator
  READER        the reader (default: target/release/examples/read_pdf of this repo; build it with
                cargo build --release --examples)
  GENDIR        the set's folder (default: target/measure/set)
  GENOUT        where this run's readings and scores go (default: GENDIR), so several readers can be
                measured on one set
  EXCLUDE       with pick: other sets' set.tsv (or plain lists of file names, one a line),
                separated by the path separator, whose scores are left out (a set kept back)
  FMV_NAMES     with pick: a regular expression a score's file name must start with
  FMV_FIRST     with engrave, read and score: only the set's first N scores (a style is tried on
                a part of a set; pick's order is random, so the first N are a sample)

A staff's bar is right when its notes (each one's start, pitch as spelled and length; grace notes
and rests apart) are the key's; unread when the reader left it as a rest and said so; wrong
otherwise. A score the reader refuses, or reads with another number of staves than the key,
counts all its staves' bars as refused or misaligned. Where it reads another number of bars, the
bars are paired by what they hold, and a bar of the key with no partner is miscounted
(miscounted.tsv says which). The key's bars are the page's: measures with a barline between them
that is not printed (a bar split to run on over a system's end) are one bar.

Keep two sets: one to work on and one kept back (EXCLUDE), read only to score a finished change.
A fix made by looking at a set's wrong bars says little about that set. A kept-back set that has
been scored many times is itself worn: pick a fresh one (EXCLUDE both) now and then."""
import collections, json, os, random, re, shutil, subprocess, sys, zipfile
import xml.etree.ElementTree as ET
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import marks as marks_py
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction as F

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EXE = ".exe" if os.name == "nt" else ""
MSCORE = os.environ.get("MUSESCORE", "")
READER = os.environ.get("READER", os.path.join(REPO, "target", "release", "examples", "read_pdf" + EXE))
SOURCES = [d for d in os.environ.get("FMV_SOURCES", "").split(os.pathsep) if d]
G = os.path.join(REPO, "target", "measure", "set")
STEPS = "cdefgab"


# GENDIR: another set's folder (its src, pdf, back, set.tsv). GENOUT: where this run's readings and
# scores go (out, score.tsv, wrong.tsv), so several readers can be measured on one set at once.
G = os.environ.get("GENDIR", G)
OUT = os.environ.get("GENOUT", G)
# A kept-back set (its folder holds a file KEPT, or held.py says so): its counts are written and
# printed, and no table that names a bar's notes or marks (wrong.tsv, marks-wrong.tsv).
KEPT = os.path.exists(os.path.join(G, "KEPT")) or bool(os.environ.get("FMV_KEPT"))


def sub(name, style):
    base = OUT if name in ("out", "score", "wrong", "miscounted", "marks") else G
    return os.path.join(base, name + ("-" + style if style else ""))


def pick(n, seed):
    if not SOURCES:
        sys.exit("FMV_SOURCES names no folder of scores")
    os.makedirs(os.path.join(G, "src"), exist_ok=True)
    rnd = random.Random(seed)
    taken = set()
    for listed in os.environ.get("EXCLUDE", "").split(os.pathsep):
        if listed:
            for l in open(listed, encoding="utf-8"):
                c = l.rstrip("\r\n").split("\t")
                # a set.tsv's third column is the path; a plain list has the name alone
                taken.add(re.split(r"[\\/]", c[2] if len(c) > 2 else c[0])[-1].strip())
    names = re.compile(os.environ.get("FMV_NAMES", ""))
    found = []
    for d in SOURCES:
        for f in sorted(os.listdir(d)):
            if f.endswith((".mxl", ".musicxml")) and f not in taken and names.match(f):
                found.append((os.path.join(d, f), os.path.basename(d)))
    chosen = rnd.sample(found, min(n, len(found)))
    with open(os.path.join(G, "set.tsv"), "w", encoding="utf-8") as o:
        for i, (p, kind) in enumerate(chosen):
            ext = os.path.splitext(p)[1]
            shutil.copy(p, os.path.join(G, "src", f"{i:04}{ext}"))
            o.write(f"{i:04}\t{kind}\t{p}\n")
    print("picked", len(chosen))


def ids():
    all_ids = [l.split("\t")[0] for l in open(os.path.join(G, "set.tsv"), encoding="utf-8")]
    first = os.environ.get("FMV_FIRST")
    return all_ids[:int(first)] if first else all_ids


def style_file(style):
    for d in (G, os.path.join(os.path.dirname(os.path.abspath(__file__)), "styles")):
        if os.path.exists(os.path.join(d, style + ".mss")):
            return os.path.join(d, style + ".mss")
    sys.exit(f"no style file {style}.mss in the set's folder or tools/measure/styles")


def src_of(i):
    for ext in (".mxl", ".musicxml"):
        p = os.path.join(G, "src", i + ext)
        if os.path.exists(p):
            return p


def engrave(style):
    if not MSCORE:
        sys.exit("MUSESCORE names no MuseScore to engrave with")
    out = sub("pdf", style)
    back = sub("back", style)
    os.makedirs(out, exist_ok=True)
    os.makedirs(back, exist_ok=True)
    jobs = []
    for i in ids():
        pdf = os.path.join(out, i + ".pdf")
        if not os.path.exists(pdf):
            # the PDF, and the score as MuseScore took it in, written out again
            jobs.append({"in": src_of(i), "out": [pdf, os.path.join(back, i + ".musicxml")]})
    for k in range(0, len(jobs), 40):
        job = os.path.join(G, "job" + ("-" + style if style else "") + ".json")
        json.dump(jobs[k:k + 40], open(job, "w"))
        cmd = [MSCORE, "-j", job]
        if style:
            cmd += ["-S", style_file(style)]
        try:
            subprocess.run(cmd, capture_output=True, timeout=1800)
        except subprocess.TimeoutExpired:
            print("timeout at", k)
        print("engraved", min(k + 40, len(jobs)), "of", len(jobs), flush=True)
    print("pdfs:", len([f for f in os.listdir(out) if f.endswith(".pdf")]))


def read(style):
    pdfs, out = sub("pdf", style), sub("out", style)
    os.makedirs(out, exist_ok=True)

    def one(i):
        pdf = os.path.join(pdfs, i + ".pdf")
        if not os.path.exists(pdf):
            return
        env = dict(os.environ, FMV_UNREAD="1")
        text = "refused: the reader could not be run"
        # (Windows may hold a newly built reader back while it scans it: wait and try again)
        for attempt in range(6):
            try:
                r = subprocess.run([READER, pdf, os.path.join(out, i + ".fmn"), os.path.join(out, i + ".musicxml")],
                                   capture_output=True, timeout=300, env=env)
                text = (r.stdout + r.stderr).decode("utf-8", "replace")
                break
            except subprocess.TimeoutExpired:
                text = "refused: timeout"
                break
            except OSError:
                import time
                time.sleep(10)
        open(os.path.join(out, i + ".log"), "w", encoding="utf-8").write(text)

    for f in os.listdir(out):
        os.remove(os.path.join(out, f))
    with ThreadPoolExecutor(8) as ex:
        list(ex.map(one, ids()))
    logs = [f for f in os.listdir(out) if f.endswith(".log")]
    print("read", len(logs))
    unrun = [f for f in logs if "the reader could not be run" in open(os.path.join(out, f), encoding="utf-8").read()]
    if unrun:
        print(f"WARNING: the reader could not be run on {len(unrun)} ({' '.join(sorted(unrun)[:8])}): read again")


def load_xml(path):
    if path.endswith(".mxl"):
        z = zipfile.ZipFile(path)
        name = next(n for n in z.namelist() if n.endswith((".xml", ".musicxml")) and "META-INF" not in n)
        return ET.fromstring(z.read(name))
    return ET.parse(path).getroot()


def xml_bars(root, spans=None):
    """(staff keys top to bottom, [per measure {staff key: sorted notes}], [measure numbers]); a note is
    (start, (step, alter, octave), length), grace notes and rests left out. `spans`, a list, is
    given each measure's bar and where in the bar the measure begins (marks.py)."""
    staff_keys, per_part, numbers = [], [], []
    per_part_open, per_part_len = [], []
    for pi, part in enumerate(root.findall("part")):
        nstaves, div, bars = 1, 1, []
        nums, lengths, opens = [], [], []
        for m in part.findall("measure"):
            t = last = reach = F(0)
            notes = collections.defaultdict(list)
            hidden = False
            for el in m:
                reach = max(reach, t)
                if el.tag == "barline":
                    hidden |= el.get("location", "right") == "right" and el.findtext("bar-style") == "none"
                if el.tag == "attributes":
                    if el.find("divisions") is not None:
                        div = int(el.find("divisions").text)
                    if el.find("staves") is not None:
                        nstaves = max(nstaves, int(el.find("staves").text))
                elif el.tag == "backup":
                    t -= F(int(el.find("duration").text), div)
                elif el.tag == "forward":
                    t += F(int(el.find("duration").text), div)
                elif el.tag == "note":
                    grace = el.find("grace") is not None
                    chord = el.find("chord") is not None
                    d = el.find("duration")
                    dur = F(int(d.text), div) if d is not None else F(0)
                    onset = last if chord else t
                    st = int(el.find("staff").text) if el.find("staff") is not None else 1
                    p = el.find("pitch")
                    if p is not None and not grace and el.get("print-object") != "no":
                        alter = p.find("alter")
                        notes[(pi, st)].append((onset, (STEPS.index(p.find("step").text.lower()),
                                                        int(float(alter.text)) if alter is not None else 0,
                                                        int(p.find("octave").text)), dur))
                    if not chord and not grace:
                        last = t
                        t += dur
            bars.append(notes)
            nums.append(m.get("number"))
            lengths.append(max(reach, t))
            opens.append(hidden)
        per_part.append(bars)
        per_part_open.append(opens)
        per_part_len.append(lengths)
        numbers = numbers or nums
        staff_keys += [(pi, s) for s in range(1, nstaves + 1)]
    n = min((len(b) for b in per_part), default=0)
    out, nums_out = [], []
    # a measure after a barline that is not printed (in any part) is the same bar on the page: a
    # bar the program split to break it over a system's end, or to hide a barline
    at, joined = F(0), False
    for i in range(n):
        merged = {} if not joined else out[-1]
        for bars in per_part:
            for k, v in bars[i].items():
                merged[k] = sorted(merged.get(k, []) + [(o + at, p, d) for o, p, d in v])
        if not joined:
            out.append(merged)
            nums_out.append(numbers[i])
        if spans is not None:
            spans.append((len(out) - 1, at))
        joined = all(o[i] for o in per_part_open) and i + 1 < n
        at = at + max(l[i] for l in per_part_len) if joined else F(0)
    return staff_keys, out, nums_out


SEMIS = [0, 2, 4, 5, 7, 9, 11]


def moved(pitch, diatonic, chromatic, octaves):
    """A pitch (step, alter, octave) moved as MusicXML's <transpose> says: so many steps and so many
    semitones, and whole octaves besides; spelled by the steps."""
    step, alter, octave = pitch
    semis = 12 * octave + SEMIS[step] + alter + chromatic
    n = octave * 7 + step + diatonic
    octave2, step2 = divmod(n, 7)
    return (step2, semis - (12 * octave2 + SEMIS[step2]), octave2 + octaves)


def key_as_printed(kroot, rroot, ks, kbars, rs, rbars):
    """The key's bars with a part's notes moved to the pitch the page prints, where the key itself
    or the reading's clef says they may be written at another, and what was moved (for the log).

    A key is an editor's export, not the page. Two things are known to differ, and each is tried
    only on its own evidence: a part the key marks <transpose> is written there as its player reads
    it, and the PDF may print it at sounding pitch (or the other way about); and under a clef with
    an 8 an exporter may write the octave twice, so the key's notes stand an octave from the page's.
    A part is moved only where the reading's clef for its staff has an 8, or the key has
    <transpose>, and only if, moved, more of its bars are the reading's than unmoved and at least
    half of those compared: a part the reader has an octave out for a reason of its own stays wrong."""
    kparts, rparts = kroot.findall("part"), rroot.findall("part")
    said = []
    out = [dict(b) for b in kbars]
    n = min(len(kbars), len(rbars))
    for kk, rk in zip(ks, rs):
        steps, octaves = [((0, 0, 0), "")], [(0, "")]
        tr = kparts[kk[0]].find(".//transpose")
        if tr is not None:
            d = int(float(tr.findtext("diatonic") or 0))
            c = int(float(tr.findtext("chromatic") or 0))
            o = int(float(tr.findtext("octave-change") or 0))
            steps += [((d, c, o), "at sounding pitch (the key has <transpose>)"),
                      ((-d, -c, -o), "at written pitch (the key has <transpose>)")]
        for clef in rparts[rk[0]].iter("clef"):
            if int(clef.get("number", "1")) == rk[1]:
                if int(float(clef.findtext("clef-octave-change") or 0)):
                    octaves += [(1, "an octave up (the reading's clef has an 8)"),
                                (-1, "an octave down (the reading's clef has an 8)")]
                break
        tries = [(" and ".join(w for w in (ws, wo) if w), (st[0], st[1], st[2] + o))
                 for st, ws in steps for o, wo in octaves if ws or wo]
        if not tries:
            continue
        bars = [i for i in range(n) if kbars[i].get(kk)]

        def same(how):
            # (the reading may count a bar more or fewer: the bars are tried a few apart too)
            return max(sum(1 for i in bars if 0 <= i + off < len(rbars)
                           and [(t, moved(p, *how) if how else p, d) for t, p, d in kbars[i][kk]]
                           == rbars[i + off].get(rk, []))
                       for off in (0, -1, 1, -2, 2))

        plain = same(None)
        best = max(tries, key=lambda t: same(t[1]))
        got = same(best[1])
        if got > plain and 2 * got >= len(bars):
            for i in range(len(out)):
                if kk in out[i]:
                    out[i][kk] = [(t, moved(p, *best[1]), d) for t, p, d in out[i][kk]]
            said.append(f"staff {ks.index(kk) + 1} {best[0]}: {got} of {len(bars)} bars the reading's, {plain} unmoved")
    return out, said


# Programs that make MusicXML by reading a PDF or a scan: what they write is another reader's
# reading of the page, not what the page was engraved from.
READERS = ("PDFtoMusic", "SmartScore", "SharpEye", "PhotoScore", "Audiveris", "capella-scan", "ScanScore", "PlayScore")


def read_by(root):
    """The PDF or scan reader a key says wrote it, if one did."""
    for sw in root.iter("software"):
        for r in READERS:
            if r.lower() in (sw.text or "").lower():
                return r
    return None


def staves_as_printed(kbars, rbars, ks, rs):
    """The key's staves in the page's order, where the key has its parts in another (a key made
    from an edition's own file may list the voices otherwise than the page stacks them). Each
    staff of the reading is given the key's staff most of whose bars it holds, bar for bar; the
    order is changed only where every staff then holds half its bars with notes or more, and
    more bars agree than in the key's own order. With fewer staves in the reading than in the
    key, those of the key's staves the reading's hold, by the same rule (all the key's, as they
    were, where a staff of the reading holds none of them so)."""
    n = min(len(kbars), len(rbars))
    def same(kk, rk):
        return sum(1 for b in range(n) if rbars[b].get(rk) and kbars[b].get(kk, []) == rbars[b][rk])
    noted = {rk: sum(1 for b in range(n) if rbars[b].get(rk)) for rk in rs}
    score = {(kk, rk): same(kk, rk) for kk in ks for rk in rs}
    left, order = list(ks), []
    for rk in rs:
        best = max(left, key=lambda kk: score[(kk, rk)])
        if 2 * score[(best, rk)] < max(noted[rk], 1):
            return ks
        order.append(best)
        left.remove(best)
    if len(rs) < len(ks):
        # (fewer staves on the page: the key's staves they hold, in the page's order)
        return order
    was = sum(score[(kk, rk)] for kk, rk in zip(ks, rs))
    now = sum(score[(kk, rk)] for kk, rk in zip(order, rs))
    return order if now > was else ks


def barred_otherwise(kbars, rbars, ks, rs):
    """Whether a key holds the page's notes under other barlines than the page's: an edition
    barred by its phrases (a bar of six quarters under a C) whose key was written out in bars of
    its time, a long note then cut in two and tied. Told where more bars come out wrong than
    right, the counts differ and the reading has three bars or more that hold more than their
    time: every staff's pitches, in order from the first bar to the last with a pitch said again
    taken once, are then all but the same in the key and the reading (0.85 by difflib's measure;
    a staff's bars left unread are missing from one of them)."""
    import difflib
    def stream(bars, k):
        out = []
        for bar in bars:
            for n in sorted(bar.get(k, [])):
                if not out or out[-1] != n[1]:
                    out.append(n[1])
        return out
    return all(difflib.SequenceMatcher(None, stream(kbars, kk), stream(rbars, rk), autojunk=False).ratio() >= 0.85
               for kk, rk in zip(ks, rs))


def without_tablature(kroot):
    """The key without its parts written on six lines (a lute's or a guitar's tablature, which a
    notation program's key gives as the notes the frets sound): the reader says when it left a
    page's tablature out, and those staves are then not compared, as the page's notes are all
    that was read. A part is one of them where its one staff is said to have six lines."""
    for part in kroot.findall("part"):
        lines = {e.text for e in part.iter("staff-lines")}
        staves = {e.text for e in part.iter("staves")} - {"1"}
        if lines == {"6"} and not staves:
            kroot.remove(part)
            for sp in kroot.iter("score-part"):
                if sp.get("id") == part.get("id"):
                    sp.set("left-out", "tablature")


def score(style, notes=True):
    out, back = sub("out", style), sub("back", style)
    tally = marks_py.Tally()
    kinds = {l.split("\t")[0]: l.split("\t")[1] for l in open(os.path.join(G, "set.tsv"), encoding="utf-8")}
    tot = collections.Counter()
    per_kind = collections.defaultdict(collections.Counter)
    rows, wrong, why, miscounted = [], [], collections.Counter(), []
    moves = []
    for i in ids():
        log = os.path.join(out, i + ".log")
        key = os.path.join(back, i + ".musicxml")
        if not os.path.exists(log) or not os.path.exists(key):
            tot["scores not engraved"] += 1
            continue
        text = open(log, encoding="utf-8").read()
        try:
            kroot, kspans = load_xml(key), []
            if "left out: the tablature" in text:
                without_tablature(kroot)
            ks, kbars, knums = xml_bars(kroot, kspans)
            kmarks = marks_py.xml_marks(kroot, kspans, len(kbars))
        except Exception as e:
            tot["keys unreadable"] += 1
            continue
        nsb = len(kbars) * len(ks)
        c = collections.Counter()
        line = next((l for l in text.splitlines() if l.startswith(("read", "refused"))), "crash")
        if read_by(kroot):
            # (told by the key's own word, before anything is compared)
            c["unkeyed"] = nsb
            status = f"not compared: its key was read from the page by {read_by(kroot)}"
        elif not line.startswith("read"):
            c["refused"] = nsb
            w = re.sub(r"refused after [\d.]+m?s: ", "", line)
            w = re.sub(r"system \d+ \(page \d+\): ", "", w)
            w = re.sub(r"bar -?\d+,? ?[\w.]*: ", "", w)
            why[re.sub(r"\d+", "N", w)[:80]] += 1
            status = "refused"
            tally.lost(i, kmarks, ks)
        else:
            unread, guesses = set(), set()
            for l in text.splitlines():
                if l.startswith(("unread\t", "guessed\t")):
                    what, b, st, _ = l.split("\t", 3)
                    unread.add((b, st))
                    if what == "guessed":
                        guesses.add((b, st))
            rroot, rspans = load_xml(os.path.join(out, i + ".musicxml")), []
            rs, rbars, rnums = xml_bars(rroot, rspans)
            fmn_staves = staves_of(os.path.join(out, i + ".fmn"))
            absent = 0
            if len(rs) < len(ks):
                # staves of the key that are not on the page: a part with no note in it (a
                # rehearsal piano left empty), or an instrument a choir's copy leaves out. The
                # page's staves are compared with the key's they hold; a key's staff with notes
                # that the reading has no staff for stays counted against it
                on_page = staves_as_printed(kbars, rbars, ks, rs)
                if len(on_page) == len(rs):
                    gone = [kk for kk in ks if kk not in on_page]
                    absent = sum(1 for kk in gone for b in kbars if b.get(kk))
                    nsb -= sum(1 for kk in gone for b in kbars if not b.get(kk))
                    moves.append(f"{i} key's staves not on the page left out: {len(gone)}")
                    ks = on_page
            if len(rs) != len(ks):
                c["misaligned"] = nsb
                status = f"misaligned: {len(rs)} staves, key {len(ks)} staves"
                tally.lost(i, kmarks, ks)
            else:
                order = staves_as_printed(kbars, rbars, ks, rs)
                if order != ks:
                    moves.append(f"{i} key's staves compared in the page's order")
                    ks = order
                kbars, key_moved = key_as_printed(kroot, rroot, ks, kbars, rs, rbars)
                for m in key_moved:
                    moves.append(f"{i} {m}")
                # the bars paired by what they hold: where the reader counts a bar more or fewer
                # (a barline it does not see, or sees where there is none) only that bar is lost
                pairs = align(kbars, rbars, ks, rs)
                status = "read"
                c["misaligned"] = absent
                if len(rbars) != len(kbars):
                    status = f"read, miscounted: {len(rbars)} bars, key {len(kbars)}"
                for kb, rb in pairs:
                    if kb is None:
                        # a bar the reading has and the key has not
                        c["extra"] += len(ks)
                        continue
                    if rb is None:
                        c["miscounted"] += len(ks)
                        miscounted.append((i, knums[kb], len(rbars), len(kbars)))
                        continue
                    for si, (kk, rk) in enumerate(zip(ks, rs)):
                        name = fmn_staves[si] if si < len(fmn_staves) else "?"
                        if (rnums[rb], name) in unread:
                            c["unread"] += 1
                            key, got = kbars[kb].get(kk, []), rbars[rb].get(rk, [])
                            if (rnums[rb], name) in guesses:
                                c["guessed"] += 1
                                c["guessed right"] += key == got
                            else:
                                c["blank"] += 1
                                c["blank right"] += key == got
                            # (the key's notes that are there: pitch, start and length; pitch alone)
                            here = collections.Counter
                            c["guess notes"] += len(key)
                            c["guess notes given"] += len(got)
                            c["guess notes right"] += sum((here(key) & here(got)).values())
                            c["guess pitches"] += sum((here(n[1] for n in key) & here(n[1] for n in got)).values())
                        elif kbars[kb].get(kk, []) == rbars[rb].get(rk, []):
                            c["right"] += 1
                        else:
                            c["wrong"] += 1
                            wrong.append((i, rnums[rb], name, fmt(kbars[kb].get(kk, [])), fmt(rbars[rb].get(rk, []))))
                tally.score(i, kmarks, marks_py.xml_marks(rroot, rspans, len(rbars)), ks, rs, pairs, fmn_staves,
                            rnums, unread,
                            lambda kb, rb, si: kbars[kb].get(ks[si], []) == rbars[rb].get(rs[si], []))
                free = len(re.findall(r"(?m)^bar -?\d+ free", open(os.path.join(out, i + ".fmn"), encoding="utf-8").read()))
                if (len(rbars) != len(kbars) and c["wrong"] > c["right"] and free >= 3
                        and barred_otherwise(kbars, rbars, ks, rs)):
                    # (its bars cannot be told right from wrong one by one: none is counted)
                    wrong = [w for w in wrong if w[0] != i]
                    miscounted = [m for m in miscounted if m[0] != i]
                    c = collections.Counter(unkeyed=nsb)
                    status = "not compared: its key is barred otherwise than the page"
        tot.update(c)
        tot["scores"] += 1
        tot["scores " + status.split(":")[0].split(",")[0]] += 1
        if status.startswith("read, miscounted"):
            tot["scores miscounted"] += 1
        if status == "read" and not c["wrong"] and not c["unread"]:
            tot["scores whole and right"] += 1
        per_kind[kinds[i]].update(c)
        rows.append((i, kinds[i], status, c["right"], c["wrong"], c["unread"],
                     c["refused"] + c["misaligned"] + c["miscounted"] + c["unkeyed"]))
    tally.write(sub("marks", style), wrong=not KEPT)
    if not notes:
        tally.print()
        return
    with open(sub("score", style) + ".tsv", "w", encoding="utf-8") as o:
        for r in rows:
            o.write("\t".join(str(x) for x in r) + "\n")
    with open(sub("wrong", style) + ".tsv", "w", encoding="utf-8") as o:
        for r in [] if KEPT else wrong:
            o.write("\t".join(str(x) for x in r) + "\n")
    with open(sub("miscounted", style) + ".tsv", "w", encoding="utf-8") as o:
        for r in miscounted:
            o.write("\t".join(str(x) for x in r) + "\n")
    sb = tot["right"] + tot["wrong"] + tot["unread"] + tot["refused"] + tot["misaligned"] + tot["miscounted"] + tot["unkeyed"]
    given = tot["right"] + tot["wrong"]
    print(f"scores: {tot['scores']} ({tot['scores read']} read, {tot['scores whole and right']} whole and right, "
          f"{tot['scores refused']} refused, {tot['scores misaligned']} misaligned)")
    print(f"staves' bars: {sb}")
    if sb:
        print(f"  right      {tot['right']:6}  {100 * tot['right'] / sb:5.1f}%")
        print(f"  wrong      {tot['wrong']:6}  {100 * tot['wrong'] / sb:5.1f}%")
        print(f"  unread     {tot['unread']:6}  {100 * tot['unread'] / sb:5.1f}%  (flagged: not sure)")
        print(f"    guessed    {tot['guessed']:6}  ({tot['guessed right']} of them right, every note of the bar)")
        print(f"    left blank {tot['blank']:6}  ({tot['blank right']} of them empty in the key too)")
        if tot["guess notes"]:
            n = tot["guess notes"]
            print(f"    their notes: {n} in the key, {tot['guess notes given']} given, {tot['guess notes right']} "
                  f"right ({100 * tot['guess notes right'] / n:.0f}%), {tot['guess pitches']} of the right pitch "
                  f"({100 * tot['guess pitches'] / n:.0f}%)")
        print(f"  refused    {tot['refused']:6}  {100 * tot['refused'] / sb:5.1f}%  (the whole score refused)")
        print(f"  miscounted {tot['miscounted']:6}  {100 * tot['miscounted'] / sb:5.1f}%  (a bar of the key the reading has no bar for; {tot['scores miscounted']} scores)")
        print(f"  misaligned {tot['misaligned']:6}  {100 * tot['misaligned'] / sb:5.1f}%  (staves counted otherwise)")
        if tot["unkeyed"]:
            print(f"  not keyed  {tot['unkeyed']:6}  {100 * tot['unkeyed'] / sb:5.1f}%  (the key is another reader's reading of the page; {tot['scores not compared']} scores)")
    if tot["extra"]:
        print(f"  and {tot['extra']} staves' bars the reading has that the key has not (bars it made of one)")
    if given:
        print(f"of the bars it gave as read: {100 * tot['right'] / given:.2f}% right ({tot['wrong']} wrong of {given})")
    for w, n in why.most_common(12):
        print(f"  refused {n:3}: {w}")
    for m in moves:
        print(f"  key compared {m}")
    tally.print()


def align(kbars, rbars, ks, rs):
    """The key's bars paired with the reading's, in order: [(key bar or None, read bar or None)].
    Two bars pair by how many of their staves hold the same notes; a bar with no partner stands
    alone. Bars of equal number pair one to one."""
    n, m = len(kbars), len(rbars)
    if n == m:
        return [(i, i) for i in range(n)]

    def like(a, b):
        same = sum(1 for kk, rk in zip(ks, rs) if kbars[a].get(kk, []) == rbars[b].get(rk, []))
        return same / max(1, len(ks)) - 0.25

    gap = -0.3
    best = [[0.0] * (m + 1) for _ in range(n + 1)]
    for a in range(1, n + 1):
        best[a][0] = a * gap
    for b in range(1, m + 1):
        best[0][b] = b * gap
    for a in range(1, n + 1):
        for b in range(1, m + 1):
            best[a][b] = max(best[a - 1][b - 1] + like(a - 1, b - 1), best[a - 1][b] + gap, best[a][b - 1] + gap)
    out, a, b = [], n, m
    while a or b:
        if a and b and best[a][b] == best[a - 1][b - 1] + like(a - 1, b - 1):
            out.append((a - 1, b - 1))
            a, b = a - 1, b - 1
        # (with no bar of the reading left, the key's bar stands alone whatever the sums say:
        # they are floats, and a tie may not compare equal)
        elif a and (not b or best[a][b] == best[a - 1][b] + gap):
            out.append((a - 1, None))
            a -= 1
        else:
            out.append((None, b - 1))
            b -= 1
    return out[::-1]


def staves_of(fmn):
    """The staves' names in score order, from the .fmn's parts."""
    names = []
    text = open(fmn, encoding="utf-8").read()
    parts = re.findall(r"^part (\S+) \"[^\"]*\"( piano)?", text, re.M)
    used = set(re.findall(r"^([A-Za-z0-9]+(?:\.\d)?)(?:/\d)?:", text, re.M))
    for pid, piano in parts:
        n = max([int(u.split(".")[1]) for u in used if u.startswith(pid + ".")] + [2 if piano else 1])
        names += [pid] if n == 1 and pid in used or n == 1 else [f"{pid}.{k}" for k in range(1, n + 1)]
    return names


def fmt(notes):
    return " ".join(f"{float(o):g}:{STEPS[p[0]]}{'s' * p[1] if p[1] > 0 else 'f' * -p[1]}{p[2]}/{float(d):g}" for o, p, d in notes)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "pick":
        pick(int(sys.argv[2]), int(sys.argv[3]))
    else:
        style = sys.argv[2] if len(sys.argv) > 2 else ""
        {"engrave": engrave, "read": read, "score": score, "marks": lambda s: score(s, notes=False)}[cmd](style)
