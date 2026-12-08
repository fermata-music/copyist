"""A set made of a draw of CPDL editions (`draw_cpdl.js`), beside the other sets.

  python -I build_cpdl.py have SETS [SETS ...]
      The CPDL numbers the corpora hold already, as the list `draw_cpdl.js` takes for HAVE.
      SETS is a corpus's folder of sets (each set a folder with a sources.tsv).

  python -I build_cpdl.py add DOWNLOADS PICKS.json SET PREFIX [--kept]
      Puts the draw's editions into the set's folder SET (made if it is not there): pdf/ID.pdf,
      back/ID.musicxml, a line in set.tsv (ID, program by CPDL's icon, the PDF's address) and a
      line in sources.tsv (ID, CPDL number, page, editor, copyright, posted, what the PDF says
      wrote it, what the MusicXML says wrote it). IDs are PREFIX and a number, going on from the
      set's last. DOWNLOADS holds the cpdlx-NUMBER.pdf / .mxl / .xml files as the browser saved
      them. With --kept the set is a kept-back one: it is given the file KEPT, which the
      measuring tools go by (CONTRIBUTING.md), and it belongs in the corpus of kept-back sets.

It is blind to what the scores hold: it copies files and reads who wrote them, and prints
counts and the numbers it could not add. The editions are their editors': a set lives in a
private corpus, never in this repository.
"""
import json, os, re, shutil, sys, zipfile


def numbers(sets_dirs):
    have = set()
    for sets in sets_dirs:
        for name in sorted(os.listdir(sets)):
            src = os.path.join(sets, name, "sources.tsv")
            if os.path.exists(src):
                for line in open(src, encoding="utf-8"):
                    f = line.rstrip("\n").split("\t")
                    if len(f) > 1 and f[1].isdigit():
                        have.add(f[1])
    return sorted(have, key=int)


def pdf_says(b):
    out = []
    for k in (rb"Creator", rb"Producer"):
        m = re.search(rb"/" + k + rb"\s*\(((?:[^()\\]|\\.)*)\)", b)
        if m:
            v = re.sub(rb"\\(.)", rb"\1", m.group(1))
        else:
            m = re.search(rb"/" + k + rb"\s*<([0-9A-Fa-f\s]+)>", b)
            v = bytes.fromhex(re.sub(rb"\s", b"", m.group(1)).decode()) if m else b""
        v = v[2:].decode("utf-16-be", "replace") if v[:2] == b"\xfe\xff" else v.decode("latin-1")
        out.append(re.sub(r"\s+", " ", v).strip())
    return " / ".join(x for x in out if x)


def musicxml(path):
    b = open(path, "rb").read()
    if b[:2] == b"PK":
        z = zipfile.ZipFile(path)
        c = z.read("META-INF/container.xml").decode("utf-8", "replace")
        b = z.read(re.search(r'full-path="([^"]+)"', c).group(1))
    assert len(b) < 50_000_000
    return b


def add(down, picks_path, dest, prefix, kept):
    picks = json.load(open(picks_path, encoding="utf-8"))
    picks = picks["picks"] if isinstance(picks, dict) else picks
    os.makedirs(os.path.join(dest, "pdf"), exist_ok=True)
    os.makedirs(os.path.join(dest, "back"), exist_ok=True)
    set_tsv, src_tsv = os.path.join(dest, "set.tsv"), os.path.join(dest, "sources.tsv")
    n = sum(1 for _ in open(set_tsv, encoding="utf-8")) if os.path.exists(set_tsv) else 0
    held = set(numbers([os.path.dirname(os.path.abspath(dest))]))
    rows, src, missing = [], [], []
    for p in picks:
        if p["no"] in held:
            missing.append(f"{p['no']} (in a set already)")
            continue
        pdf = os.path.join(down, f"cpdlx-{p['no']}.pdf")
        mx = next((os.path.join(down, f"cpdlx-{p['no']}.{e}") for e in ("mxl", "xml", "musicxml")
                   if os.path.exists(os.path.join(down, f"cpdlx-{p['no']}.{e}"))), None)
        if not os.path.exists(pdf) or not mx:
            missing.append(p["no"])
            continue
        try:
            key = musicxml(mx)
        except Exception as e:
            missing.append(f"{p['no']} (MusicXML: {type(e).__name__})")
            continue
        i = f"{prefix}{n:02}"
        n += 1
        shutil.copy(pdf, os.path.join(dest, "pdf", i + ".pdf"))
        open(os.path.join(dest, "back", i + ".musicxml"), "wb").write(key)
        sw = re.search(rb"<software>([^<]*)</software>", key)
        rows.append(f"{i}\t{p['stratum']}\t{p.get('pdf_url', '')}")
        src.append("\t".join([i, p["no"], p["page"], p["editor"], p["copy"], p["posted"],
                              pdf_says(open(pdf, "rb").read()),
                              sw.group(1).decode("utf-8", "replace") if sw else ""]))
    for path, lines in ((set_tsv, rows), (src_tsv, src)):
        with open(path, "a", encoding="utf-8", newline="\n") as o:
            o.write("".join(r + "\n" for r in lines))
    if kept:
        open(os.path.join(dest, "KEPT"), "a").close()
    print(os.path.basename(os.path.normpath(dest)), len(rows), "added", "(kept back)" if kept else "")
    print("not added:", ", ".join(missing) or "none")


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) >= 2 and a[0] == "have":
        print(json.dumps(numbers(a[1:])))
    elif len(a) >= 5 and a[0] == "add":
        add(a[1], a[2], a[3], a[4], "--kept" in a[5:])
    else:
        sys.exit(__doc__)
