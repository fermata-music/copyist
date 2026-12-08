// A draw of CPDL editions for a set: so many of each notation program, picked by a seed.
//
// CPDL (cpdl.org) asks a visitor to show they are a person, so this runs in a person's own
// browser: open any page of https://www.cpdl.org/wiki/, pass the check, open the developer
// console, set the three values below, paste the whole file and press Enter. It
//
//   1. lists the pages that carry each program's icon and a MusicXML file,
//   2. picks, by SEED, WANT editions of each program that have one PDF and one MusicXML file and
//      are not among HAVE (the CPDL numbers the corpora hold: `build_cpdl.py have`),
//   3. saves each edition's two files as cpdlx-NUMBER.pdf and cpdlx-NUMBER.mxl (or .xml), and the
//      draw as cpdlx-picks-SEED.json, to the browser's downloads folder.
//
// The same SEED, WANT and HAVE give the same draw for as long as the catalogue's pages stay as
// they are; the picks file is what records the draw. Then `build_cpdl.py add` makes the set.
// A draw is blind: nothing here opens a score, and nobody should before the set is scored.
// The editions are their editors': the files stay out of this repository.

const SEED = 20270101;          // a new number for a new draw (the first draw's was 20261208)
const HAVE = [];                // paste the output of `build_cpdl.py have` here
const WANT = [                  // [program, the icons CPDL marks its source files with, how many]
  ["sibelius", ["Sib"], 20],
  ["musescore", ["Muse", "Mscz", "MuseScore"], 7],
  ["finale", ["Mus", "Musx", "Finale"], 6],
  ["capella", ["Capx", "Cap", "Capella"], 5],
  ["lilypond", ["Ly", "LilyPond"], 5],
  ["dorico", ["Dorico"], 2],
  ["encore", ["Enc", "Encore"], 3],
  ["noteworthy", ["NWC", "Noteworthy"], 3],
];

(async () => {
  const pause = ms => new Promise(s => setTimeout(s, ms));
  const q = p => fetch("/wiki/api.php?format=json&" + p).then(r => r.json());
  // (mulberry32: the draw is the seed's)
  let seed = SEED;
  const rnd = () => {
    seed |= 0; seed = seed + 0x6D2B79F5 | 0;
    let t = Math.imul(seed ^ seed >>> 15, 1 | seed);
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
    return ((t ^ t >>> 14) >>> 0) / 4294967296;
  };
  const shuffle = a => {
    a = a.slice().sort();
    for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [a[i], a[j]] = [a[j], a[i]]; }
    return a;
  };
  const pagesWith = async tpl => {
    let c = "", n = [];
    do {
      const j = await q("action=query&list=embeddedin&einamespace=0&eilimit=500&eititle=Template:" + tpl + c);
      if (j.error) return [];
      n.push(...j.query.embeddedin.map(p => p.title));
      c = j.continue ? "&eicontinue=" + encodeURIComponent(j.continue.eicontinue) : "";
      await pause(300);
    } while (c);
    return n;
  };
  const save = (blob, name) => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob); a.download = name;
    document.body.appendChild(a); a.click(); a.remove();
  };

  console.log("listing the pages with a MusicXML file...");
  const xml = new Set(await pagesWith("XML"));
  const have = new Set(HAVE.map(String));
  const usedPages = new Set();
  const picks = [];
  for (const [name, tpls, want] of WANT) {
    const pages = new Set();
    for (const t of tpls) for (const p of await pagesWith(t)) pages.add(p);
    const cand = shuffle([...pages].filter(p => xml.has(p)));
    const icon = new RegExp("\\{\\{(" + tpls.join("|") + ")\\}\\}", "i");
    let got = 0, tried = 0;
    for (const page of cand) {
      if (got >= want || tried >= want * 10) break;
      if (usedPages.has(page)) continue;
      tried++;
      const j = await q("action=parse&prop=wikitext&page=" + encodeURIComponent(page));
      await pause(350);
      if (j.error) continue;
      // an edition is a line that starts with its posting date; its files are on that line
      const ok = [];
      for (const b of j.parse.wikitext["*"].split(/\n\*\s*(?=\{\{PostedDate)/).slice(1)) {
        const head = b.split("\n")[0];
        const one = re => (b.match(re) || [])[1] || "";
        const no = one(/\{\{CPDLno\|(\d+)\}\}/);
        const pdf = (head.match(/\[\[Media:([^\]|]+\.pdf)\|/i) || [])[1];
        const mx = (head.match(/\[\[Media:([^\]|]+\.(?:mxl|xml|musicxml))\|\{\{XML\}\}/i) || [])[1];
        const pdfs = (head.match(/\.pdf\|/gi) || []).length;
        if (no && pdf && mx && icon.test(head) && pdfs === 1 && !have.has(no)) {
          ok.push({stratum: name, page, no, pdf, mx, copy: one(/\{\{Copy\|([^}]*)\}\}/),
                   editor: one(/\{\{Editor\|([^|}]*)/), posted: one(/\{\{PostedDate\|([^}]*)\}\}/)});
        }
      }
      if (ok.length) {
        const e = ok[Math.floor(rnd() * ok.length)];
        picks.push(e); have.add(e.no); usedPages.add(page); got++;
      }
    }
    console.log(name + ": " + got + " of " + want + " (" + cand.length + " pages, " + tried + " looked at)");
  }

  const failed = [];
  for (const p of picks) {
    try {
      for (const [f, kind] of [[p.pdf, "pdf"], [p.mx, "mx"]]) {
        const j = await q("action=query&prop=imageinfo&iiprop=url&titles=" + encodeURIComponent("File:" + f));
        const pg = Object.values(j.query.pages)[0];
        if (!pg.imageinfo) throw new Error("no address for its " + kind);
        const u = pg.imageinfo[0].url;
        const r = await fetch(new URL(u).pathname);
        if (!r.ok) throw new Error(kind + " " + r.status);
        save(await r.blob(), "cpdlx-" + p.no + "." + (kind === "pdf" ? "pdf" : f.split(".").pop().toLowerCase()));
        p[kind + "_url"] = u;
        await pause(600);
      }
    } catch (e) { failed.push(p.no + ": " + e); }
  }
  save(new Blob([JSON.stringify({seed: SEED, want: WANT, picks}, null, 1)], {type: "application/json"}),
       "cpdlx-picks-" + SEED + ".json");
  console.log("drawn " + picks.length + "; not fetched: " + (failed.join("; ") || "none"));
})();
