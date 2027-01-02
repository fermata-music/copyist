# How well copyist reads, and how it got there

The README gives the summary. This is the detail: how the reader is measured, where it stands,
and how each round of work moved the numbers, kept-back sets included. Every figure is for the
reader alone: no model, no picture, no person.

## How it is measured

**Generated answer keys** (`tools/measure`). MuseScore engraves MusicXML songs to PDF and writes
out what it engraved; the reader reads the PDF; the two are compared one staff's bar at a time.
A staff's bar is *right* when its notes (start, pitch as spelled, length; grace notes and rests
apart) are the key's, *unread* when the reader listed it as not sure (given as a guess, or a rest where
no note was seen), *wrong* otherwise. Of the unread, the measure also says how many guesses are
right: they are never counted with the bars given as read.
Where the reading has another number of bars than the key, bars are paired by what they hold, so
a barline missed costs its bar and not the score; a bar the key keeps as two with no barline
printed between them counts as the one bar the page shows.

*Of the bars given as read, right* (right / (right + wrong)) is the figure that matters most: an
unread bar says so and a person can be sent to it; a wrong bar does not.

**The marks that are not notes** (`tools/measure/marks.py`). The measure above is of notes alone,
and a pedal written on both staves of a piano passes it. So `measure.py score` prints a second
table (and `measure.py marks` that table alone): in the same staves' bars, by the same pairing,
the key's marks against the reading's MusicXML, by kind: pedal, dynamics, hairpins, slurs, ties,
articulations, fermatas, ornaments, tremolos, arpeggios, breaths, chord symbols, lyrics (each
note's syllable, by verse), clefs, ottavas, words, tempo and rehearsal marks, segno and coda,
fingering, tuplets, glissandos, grace notes, key and time changes, repeats and endings. A mark is
*right* when the reading has it on the same staff's bar (a mark on a note: at the same note),
*missing* when only the key has it, *extra* when only the reading has it, on the *wrong staff*
when it is missing on one staff and extra on another of the same bar; a direction right but at
another time in its bar is counted as *moved*. A pedal stop (release) after a bar's last note and one at the next bar's start on the same
staff are the same mark when neither has one of its own to match in its bar (as a clef set after a bar's last note is the next bar's first). A slur the key starts or ends on a rest (an entry accident) is, once the bars' own slurs are matched, the reading's slur start on the next note after the rest or end on the nearest note before it, on the same staff and in that bar or the next or last. The key's marks in bars left unread, and in scores
not compared, are counted apart. It writes `marks.tsv` (the table), `marks-scores.tsv` (a
score's kinds) and `marks-wrong.tsv` (every mark missing, extra or on the wrong staff: score, bar,
staff, kind, which, the mark, and whether that staff's bar's notes were right). Lyrics are
compared as text and never written out: a syllable is named by its verse, its note and its length.
Some of what it counts is the key's way of writing and no fault: MuseScore gives a hairpin or a
`cresc.` between a piano's staves to the upper staff where the reader gives it to the nearer one
(most of *wrong staff*), and writes one `6` over six notes where the reader writes two triplets.

**The audit, for a PDF with no key** (`fm_vector::audit_pdf`, the `audit` example). Two things can
be told from a PDF and its reading alone. *What is printed is what is written*: each pedal sign,
dynamic, fermata, staccato, accent, tenuto, marcato, ornament, breath and ottava sign is a glyph
of the music font, counted where it stands, a system at a time, against the marks the `.fmn`
writes in that system's bars (not in a system with a bar left unread; a pedal's end may be a
hook and an ottava's sign is printed again where its line runs on, so those are told one way
only; a pedal's sign is counted for the system it stands under, and `(Ped.)` in parentheses
or a sign set in words is not counted). And *readings that cannot be right*: a pedal written on two staves where one is printed,
or on a voice's staff; a pedal let up that was never down, or down twice; the same dynamic in
one bar on both staves of a piano where one is printed; a slur or hairpin closed that was never
opened, or never closed; a pedal, dynamic or hairpin on a staff with no note in the bar. Each
finding has a weight (1 to 4), and a bar's, a system's and a PDF's suspicion are the sums. On
the working set, where the keys can check it, 89% of the bars it flags do hold a mark the key
says is wrong (39% of all bars do), but it flags under a fifth of those: it does not see slurs,
ties, words or lyrics, nor a mark on the wrong staff of a piano.

**The proof sheet** (`tools/audit/proof.py`): one local HTML page for a batch of audited PDFs,
its most suspect systems first, each as the PDF draws it (`fm_vector::page_svg`) above the same
bars engraved back from the reading by MuseScore, the audit's reasons beside it. The pages are
other people's: the sheet is written where it is told to and is never committed or published.

```sh
# the marks, with the notes (GENDIR the set, GENOUT where the readings and scores go)
python tools/measure/measure.py read && python tools/measure/measure.py score
python tools/measure/measure.py marks                  # the marks' table alone

# the audit: one PDF, or a list of them (a path a line), eight at a time; run again to retry
cargo build --release -p fm-vector --examples
target/release/examples/audit SCORE.pdf OUT.json [OUT.musicxml [OUT.fmn]]
python tools/audit/audit.py LIST.txt OUTDIR            # OUTDIR/index.tsv, ranked.tsv

# the proof sheet of one or more audited batches (MUSESCORE: MuseScore 4's executable)
python tools/audit/proof.py OUTDIR [OUTDIR2 ...] --out PROOFDIR --top 50 --per-pdf 4
```

**The sets.** All are songs for voice and piano, and some choral, from one catalogue, engraved by
MuseScore 4 at its default settings unless said otherwise.

| set | scores | staves' bars | use |
| --- | --- | --- | --- |
| working | 298 | 51,160 | worked on and tuned on |
| kept back | 197 | 32,267 | scored only to confirm a finished round |
| fresh | 296 | 57,677 | picked in round 6 from songs neither had; scored three times, counts only |
| fresh2 | 276 | 49,748 | picked in round 7 from the catalogue's last unused songs; scored twice, counts only |
| real (all 17, as scored) | 17 | 2,539 | library PDFs with their own MusicXML beside them; scored once; every past figure of "real" is over these 17 |
| realheld (the real set's kept-back 12, from 2 Dec) | 12 | 1,798 | the remainder after `realopen` left; counts only: compiled and measured, never tuned on |
| realopen (from 2 Dec; PDFs too from 3 Dec) | 5 | 741 | five of the real set's files, MusicXML and PDF, open for study and tuning (below) |
| cpdl (from 8 Dec) | 55 | 18,094 in the 53 with a key | CPDL editions with the edition's own MusicXML as key: four that outside fixes were made for and 51 of a random draw by program (below); open |
| cpdlheld (from 8 Dec) | 49 | 18,085 | the other half of the same draw; counts only, never tuned on |
| synth (from 13 Dec) | 40 | 1,290 | generated songs (`fm-transcribe/tests/synth/repeats.rs`): repeats whose endings outnumber the verses at a D.S. or D.C.'s target, and their controls; each song's meaning in `expect.tsv`; open |

Nobody looks into the kept-back, fresh, fresh2 or `realheld` sets' bars: only their counts are read.
A fault found there is described, not fixed against them. The catalogue has no unused songs left,
so a further honest test needs songs from elsewhere.

### 2 Dec: five of the real set's files move into the open set `realopen`

The user decided that a few of the real set's files may be opened so that the rows the Fermata
side-by-side comparison cannot explain on them (dynamics, slurs, tuplets, chord symbols, tempos)
can be studied. Moved (their MusicXML copied, in the library's names `rNN.musicxml`): `r00`
(Faure, Le Secret; Finale v25), `r02` (Faure, Notre Amour; Finale v25), `r07` (Les Feuilles Mortes;
Dorico 6.2), `r11` (K-Pop Free; Soundslice export), `r14` (From the Start; Soundslice export):
741 staves' bars of the real set's 2,539. Their unexplained rows: tempos 1 and 2 (`r00`, `r02`),
tuplets 8 (`r07`), slurs 58 and chord symbols 2 (`r11`), dynamics 12 and chord symbols 8 (`r14`).

The rule was blind to content, applied before any chosen file was opened, from file names, the
`<software>` and `<encoding-date>` elements, sizes, bar counts and the per-field counts of the
unexplained rows (no row's value was read): the cheapest file (fewest staves' bars) of Finale and
of Dorico with an unexplained row; the one file with slurs; the cheapest file with both dynamics
and chord symbols that has no twin (a twin left behind would leak its pair: `r08`/`r09`,
`r03`/`r04`, `r05`/`r06` are one piece each); then any kind with fewer than 3 rows gets the
cheapest file that has more (tempos, so `r02`). No file written by Sibelius is among the 17, so
Sibelius is not covered. The two other producers present, Soundslice's exporter (eight files) and
a capella converter (one), are covered by `r11` and `r14` only by chance of the rule.

The other 12 files (1,798 staves' bars) stay kept back and counts-only. Every past score of "real"
(73.0% right, 7 whole scores, and the rest) included the five files that have moved; kept-back
figures from now on are over the remainder of 12 and will not compare with those. `realopen`
is never a test of the reader: it is studied, and tuned on.

### 3 Dec: golden's `real` set is split into `realopen` and `realheld`

The split of 2 Dec is now in the frozen golden set itself. `golden/sets.tsv` no longer has `real`:
it has `realopen` (r00, r02, r07, r11, r14; kind `open`) and `realheld` (r01, r03, r04, r05, r06,
r08, r09, r10, r12, r13, r15, r16; kind `kept`), each with its own folder of PDFs, MusicXML and
`set.tsv` under `sets/`, its own readings and manifest. Nothing was read again: the 17 readings
frozen for `real` were divided by file, 13 and 34 manifest lines, 4 and 11 compiled texts, the
hashes unchanged. The old `golden/real` is kept beside golden as `real-before-split-2026-12-03`.

- **`realopen` is open in full**: the five files' PDFs as well as their MusicXML may be opened,
  studied and used to tune the PDF reader. `same.py` compares its readings by hash and does not
  score it; the laws name its failures with their reasons, as for the working set (kind `open`).
- **`realheld` is never tuned on**: its 12 files are compiled and measured only, by counts and
  file names. No tool prints their content.
- **Open does not mean committable.** No PDF and no MusicXML file of the real set, open or held, is
  committed to git unless it is verified to be in the public domain. They stay in the golden folder
  outside the repository. A fixture made for a fault found there is written anew, minimal, with
  made-up notes and no lyric text.
- Scores of "real" before 2 Dec were over all 17 and compare with neither set.

### 3 Dec: golden re-frozen once for apostrophes; 8 more test texts

A bare curly apostrophe in a lyrics line (`s’io`) now stays curly; before, the compiler wrote it
straight unless it was escaped. This is the one change to what frozen texts compile to since golden
was frozen: 2 texts (both tests' texts, 3 apostrophes), verified character by character against the
old compiler's output; no reading and no score changed, because the PDF reader writes a lyric's
apostrophe straight itself. The old lines are kept in `refreeze-apostrophe-2026-12-03` beside
golden. Golden also gained 8 test texts additively (the loudness forms `\mf:72`, `\loud:72`): the
tests' records went from 363 to 371 and the texts compiled from 1,429 to 1,437. The working set
stays at 99.80% right, 103 wrong of 50,673.

### 3 Dec: golden gained 40 test texts

The frozen golden set gained 40 test texts, additively (13 and 27): the tests' records went from
323 to 363 and the texts compiled from 1,389 to 1,429. No old line changed. The working set stays
at 99.80% right, 103 wrong of 50,673.

### 8 Dec: seven outside fixes landed; the open set `cpdl`; golden frozen again

Seven pull requests from a reader of choral PDFs (fermata-music/copyist#5 to #11) were merged:
staff lines filled as thin boxes (a MuseScore 3 export), barlines as thin as the stems before a
thick final one (Finale 2004), Sibelius's and Finale's breves, Sibelius's breve rest and the 8
under its treble clef, an editorial accidental printed over its note, and two voices' dots printed
one on the other. Each was read against main alone and all together (`tools/same/against.py`,
written for this).

- **The four CPDL editions they were made for are the open set `cpdl`** (`c00` to `c03`; three
  have the edition's MusicXML). Before: one refused, 122 wrong of the 376 staves' bars given as
  read (67.6% right). After: 4 wrong of 424 (99.1%), nothing unread; `c00` reads but its key
  counts another number of staves, so its 63 are not compared. They are their editors'
  editions (CPDL's licence, or the editor's own terms), not public domain: they stay outside the
  repository.
- **`realopen`'s `r11`, refused before as "not a notation program's PDF", is read**: its staff
  lines are filled boxes too. 255 of its 270 staves' bars are right, 12 wrong, 3 unread. The 12
  are open to study and not looked at yet.
- **The dots fix was narrowed.** As sent it merged every two dots at one place, which took a dot
  from two voices' heads set side by side (the working set's 0037, bar 47: 103 wrong to 104) and
  changed ten kept-back readings. Now dots at one place are one only by a head two chords share,
  only where the dots as printed fit no chords, and only where both chords come out dotted
  alike. The working set, `held` and `fresh` read as before.
- **Known and not mended: one bar of `fresh2` (0256) went from unread to wrong** with the dots
  fix, narrowed as it is (211 wrong to 212 of 48,935 given as read; unread 715 to 714). It is
  kept back and was not looked at; it has not been reproduced on the working set.
- **Golden had drifted before this.** Four kept-back readings at main differed from golden
  (`held` 0062, 0083, 0169; `fresh2` 0161), most likely since the stem fix of 5 Dec, which was
  merged where the sets were not at hand. Their counts of right, wrong and unread are golden's,
  so what moved is not a note. `CONTRIBUTING.md` now says how a change is landed: golden is what
  main gives, always.
- Golden was frozen again at 39a3da4 with `cpdl` added: 14 files of readings changed or new in
  the old sets (`held` 6, `fresh2` 5, `realopen` 3: those above), 12 new for `cpdl`; the texts compiled went from 1,440 to 1,445. The golden
  before is kept beside it as `before-pzfreo-2026-12-08`. The working set stays at 99.80% right,
  103 wrong of 50,673.

### 8 Dec: a hundred CPDL editions, drawn by program as a real library has them

Every keyed set but the 17 of `real` was MuseScore 4's engraving of songs for voice and piano,
and the library is not that: of its 647 engraved PDFs about 260 are Sibelius's and 102 in SMuFL
fonts ("The library", below). No Sibelius PDF had a key anywhere. So 100 editions were drawn from
CPDL, which has some 44,000 pages with a MusicXML file beside the PDF: pages with the edition's
PDF, its MusicXML and the program's own file on one line, shuffled with a fixed seed, taken in
order until each program had its share: Sibelius 40, MuseScore 14, Finale 12, capella 10,
LilyPond 10, Encore 5, NoteWorthy 5, Dorico 4. Sibelius, SMuFL (MuseScore and Dorico), capella
and Finale stand roughly as in the library; the library's Doremi (64) is not on CPDL, and its
share went to the programs CPDL has that the library's unnamed rest may hold. Every other edition
of each program, in the order drawn, went to the open set `cpdl` (51, after its four) and the
rest to the kept-back `cpdlheld` (49): a split by the draw's order, before any file was opened.
`sources.tsv` in each set has the CPDL number, page, editor, copyright and what the PDF and the
MusicXML say wrote them. 25 of the 104 are marked public domain; the rest are their editors'
(CPDL's licence, the editor's own terms, or CC BY-NC-SA). None is in the repository.

The reader at 39a3da4, staves' bars against the edition's MusicXML:

| | scores | read | refused | right | wrong | unread | of the bars given as read, right |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `cpdl` (open) | 53 with a key | 26 | 23 | 6,821 (37.7%) | 670 | 2,404 | 91.1% |
| `cpdlheld` (kept back) | 49 | 29 | 20 | 9,131 (50.5%) | 833 | 1,515 | 91.6% |

By program, the two sets together (scores read of scores; of the bars given as read, right):
Sibelius 22 of 41, 91.8%; MuseScore 8 of 14, 95.1%; Finale 10 of 13, 98.9%; capella 9 of 10,
65.8%; LilyPond 3 of 10; Dorico 3 of 4, 93.5%; Encore 0 of 5; NoteWorthy 0 of 5. The 43 refusals:
20 a staff with no clef found at its start, 11 no staves drawn as lines, 10 a music font with no
table, 1 no barlines, 1 a time signature.

How to read these:

- **The two halves agree** (91.1% and 91.6%; 23 and 20 refused), so the draw is large enough to
  say where the reader stands on choral PDFs as other programs write them: well under the
  generated sets' 99.5%, and it refuses two in five.
- **The key is not the generated sets' key.** There MuseScore wrote the PDF and the key from one
  score at one moment. Here an editor exported the MusicXML, perhaps from another version of the
  file, another transposition, or with parts the PDF does not print (four of `cpdl` count another
  number of staves than their key). Some of "wrong" is the key's. How much is not known until the
  open set's wrong bars are looked at; none has been.
- **This is choral music**, most of it early: breves, ficta, octave clefs, four staves with one
  voice each. It is what CPDL has, and what the people who sent the fixes read; it is not the
  library's songs with piano.
- `tools/measure/measure.py` paired the bars of a reading that has more or fewer than its key by
  comparing sums of floats for equality, and ran off the start of the reading where a tie did not
  compare equal. Mended; the generated sets score as before.

Golden has both sets (`cpdl` open, `cpdlheld` kept); from later the same day, each in its own
repository (below).

### 8 Dec: the kept-back sets in a repository of their own, scored by `held.py` with a ledger

The sets and golden were one folder on one machine. They are now two private repositories, and
neither names a folder of the machine it was made on (`golden/sets.tsv` names a set's folder from
golden; a set's `set.tsv` keeps a source's file name, not its path).

- `copyist-corpus`: the sets worked on (`gen`, `realopen`, `cpdl`) and their golden.
- `copyist-heldout`: the kept-back sets (`held`, `fresh`, `fresh2`, `realheld`, `cpdlheld`), their
  keys, their frozen readings with a golden of their own, the whole CPDL draw as downloaded, and
  the ledger. Work on the reader does not need it checked out.

`same.py` says SAME on each golden at 39a3da4's reader (694 and 1,167 texts compiled; the tests'
374 records are in both). The laws that read the catalogue run with the first.

A kept-back set is scored by `tools/measure/held.py` alone: on a committed tree, a commit once,
counts out (the set's, each program's, each score's by name), the readings deleted, a line in
`ledger.tsv`. The scorer writes no bar's notes for a set whose folder holds `KEPT`. A set scored
ten times is worn: its replacement is drawn and scored once, and then the worn set is opened and
moves to the sets worked on, for good. `CONTRIBUTING.md` has the rules and what they do not stop.

**The target, as it will be counted.** For each program, two figures on `cpdlheld` (and on each
set drawn after it): the scores read of the scores drawn, and of the staves' bars given as read,
those that are the key's. "99% across the programs" is the second at 99% for every program with
the first no lower than nine in ten; today they are 29 of 49 and 91.6% (by program above). A
score whose key counts other staves than the PDF prints is out of the second figure by the
scorer's own rule.

**Where the open set says the losses are** (53 keyed scores of `cpdl`; nothing of `cpdlheld` was
opened), most first:

1. *A staff with no clef found at its start*: 12 scores refused, 9 of them Sibelius 20 to 23 on
   macOS and 3 LilyPond. The one looked at is set in Sibelius's Helsinki and Broadway Copyist
   fonts and opens with smaller staves, as an incipit does; which of the two it is, is not known.
2. *No staves drawn as lines*: 7 refused (Encore 3, Finale 2, NoteWorthy 1, MuseScore 1), most
   printed through a PostScript driver.
3. *Systems that leave staves out*: four in five of the unread staves' bars, from four scores
   (three MuseScore PDFs written through iTextSharp, one capella) whose readings have several
   times their keys' bars: a score followed by its parts, perhaps. Not looked at.
4. *The keys*: four scores count other staves than their key; one Sibelius score (`c16`) has one
   pair of staves wrong in every bar, a third of the set's wrong bars, by a clef misread or a key
   in another pitch.
5. *capella*: 65.8% of the bars given as read right; rhythm that does not add up and voices that
   do not fill the bar.
6. *Music fonts with no table*: NoteWorthy, Encore's, MuseScore 2's.
7. *An editorial accidental holds to the bar's end* (`c02`'s four wrong bars are all accidentals).

Several of the refused Sibelius scores carry one version of Sibelius and may be one editor's:
the draw is by edition, and editions cluster by editor.

### 8 Dec: the open CPDL set worked through; refusals from 20 to 2; golden frozen again

The open set `cpdl` was studied score by score and the reader mended on it (`fix/no-clef`).
Against main's reader, with the same scorer:

| open set `cpdl` | before | after |
| --- | --- | --- |
| staves' bars right | 7,782 | 12,177 |
| wrong | 453 | 255 |
| unread | 2,465 | 1,583 |
| in scores refused | 3,697 | 332 |
| of the bars given as read, right | 94.5% | 97.95% |

The working set (894 files of readings) and `realopen` (15) read as before, to the byte. The
working set stays at 99.80% right, 103 wrong of 50,673. This is a figure on scores that were
looked at and tuned on: it says the work was done. What it holds to elsewhere is `cpdlheld`'s
figure, below.

- **What editions of old music print, now read**: an incipit or a voice's range before the
  clefs; a C or cut C over bars of two wholes (4/2); breves; an accidental over its note; barlines
  set between the staves or as ticks over them; a score bound with its parts (the parts left
  out, with a notice); a bar that holds more or less than its time, where three staves or more
  agree what it holds and it is short of twice the time.
- **What printer drivers and other programs draw, now read**: a line or a beam drawn as a bundle
  of hairlines (Windows' PostScript drivers); barlines as thin as the stems, staff by staff,
  beside wide ones; a stem drawn as a filled outline (capella: every stemmed black note was a
  sixteenth); a small staff under a choir (a rehearsal piano's); a sign set twice at one place.
- **Fonts**: NoteWorthy Composer's two, Encore's Anastasia (its staves, barlines and stems are
  glyphs, made lines again) and capella's as a printer driver embeds it (known by its outlines).
  Shape-note heads are given as the usual heads. A staff of six lines is tablature: left out,
  with a notice.
- **Refused still, and rightly**: `c26` is a picture; `c44`'s music font is embedded as bitmaps.
- **Right before and wrong now: four bars**, all an accidental printed small over a note, which
  the reading now applies and these two keys do not (`c52` bar 13; `c54` bars 3, 6 and 7). Most
  keys of the set apply them, and the same rule made many more bars right; the page does not
  say which an editor means. Right before and unread now: five bars (`c28` two, `c29` one, `c30`
  two).
- **Known and not mended**: `c14` is chant in stemless notes with no time, and is not read (and
  takes 40 seconds not to be). `c34`'s sixth staff, a voice in long notes, differs from its key
  from bar 7 on (44 of its 74 wrong bars); whether the page or the key is other is not settled.
  Free bars of twice their time or more are left unread, which loses true ones. The most unread
  bars are in `c30` (578), `c51` (268), `c28` (206) and `c29` (182), not yet looked at.
- **The scorer changed, so figures before today are not these**: a key's tablature part is not
  compared where the reader says it left the tablature out; a key's staves are compared in the
  page's order, and with the page's staves where the key has more (a part with no notes, an
  instrument a choir's copy leaves out: a key's staff with notes and no staff read for it is
  still counted against the reader); a score whose key is barred otherwise than the page is set
  aside (`c48`). Main's own row above moved from 7,049 right to 7,782 by these alone.
- **Kept-back sets are scored by `held.py` alone, at a body of work's end**, no longer compared
  reading by reading before every merge: that told which kept-back scores a change moved, every
  time, with no line in the ledger. The kept-back corpus's frozen readings are no longer kept
  up. `held.py` now keeps each score's counts and sets them beside the scoring before.
- **`cpdlheld`, scored once at the merge (`held.py`; its second line in the ledger)**: of the
  bars given as read 97.04% right (12,508 right, 381 wrong, 897 unread), 8 of 49 scores refused.
  At main before, with the scorer as it then was: 91.64% (9,131 right, 833 wrong, 1,515
  unread), 20 refused. The scorer changed between the two, so the step is the reader's and the
  scorer's together; the open set's own step by the scorer alone was 94.1% to 94.5%. By
  program: MuseScore 99.28%, Finale 99.20%, Dorico 98.20%, Sibelius 97.62%, capella 89.33%,
  LilyPond 79.25% (two scores compared; three refused). Both of NoteWorthy's and one of Encore's
  two are refused still: what was mended on the open set's did not reach them. Nothing of the
  set was looked at; these are counts.
- **The CPDL draw is in the repository** (`tools/corpus/draw_cpdl.js`, `build_cpdl.py`), for
  the next kept-back set.
- **A PDF read twice was not always read the same**: the freeze showed it (`c11`, `c17`). The
  fonts were gone through in a hash map's order; they are gone through in their keys' order now,
  and the open set read twice gives the same files.
- Golden (the sets worked on) was frozen again at the merge: the working set's and `realopen`'s
  readings are the same files, `cpdl`'s are new. The golden before is kept beside it as
  `before-noclef-2026-12-08`.

### 10 Dec: `fmn`, the compiler's command line, released (0.2.0); golden gained 2 test texts

`crates/fmn` puts the compiler behind a command line of its own (`fmn SCORE.fmn [--out F]
[--check]`, `--version`), and a release workflow builds it on a `v*` tag for five targets with
`SHA256SUMS` and the format's spec as `format.md`: what the scan-to-score skill pins, so the
language has one owner. No reading changed (`same.py`: every set's readings and the working
set's scores the same files). The tests of the new CLI compile 2 texts of their own, added to
golden's tests record (376 records; the texts compiled 715 to 717); no old line changed. The
golden before is kept beside it as `before-fmn-2026-12-10`. The working set stays at 99.80%
right, 103 wrong of 50,673.

### 13 Dec: a repeat taken as its verses ask; the generated open set `synth`

A songbook writes "1, 2" then "3" before a D.S. al Coda whose sign is at a bar of three verses: sung
once each, the repeat is taken twice and the D.S. brings the third verse. The endings' numbers alone
made it three times and a fourth pass with no verse of its own. `barline repeat-end times=N` now
says such a count (MusicXML's `<repeat times>`), the player takes the group's last ending on the
repeat's last pass, and the reader writes the words' count in, with a notice, where a D.S. or D.C.
from a later ending returns to a bar of three or more verses, one fewer than the numbers make,
unless the page names a verse at the jump or where it returns; the review asks a `repeat` question
with the other count. The MusicXML reader says a file's repeat taken other times than the writer's
in the same words, where it closed the measure before (`same.py`'s `read_check` law found the texts
with `times=` read back closed); in the catalogue's 1,458 MusicXML files it closes 70 bars fewer
(952 to 882, `baseline.tsv` lowered). No reading of the sets changed (`against.py`: 0 of 1,070).

The case is in none of the sets (of 356 scores, 0 had the three together), so a set of its own is
generated: 40 songs for voice and piano, invented tunes and words, every shape of 2 to 5 verses at
the target, the last ending numbered for as many passes or one more, no jump, a D.S. or a D.C., and
the disagreeing shapes again with a verse named at the jump. What each means is decided from its
shape apart from the reader's rule and kept in the set's `expect.tsv`; fm-transcribe's test `synth`
holds the rule, the player and both MusicXML readers to it on the texts, and the example
`synth_repeats` writes the set and scores a reading against it. Engraved by MuseScore 4 and read: 40
of 40 repeats as meant (the notice on the 10 that need it, on no other), 1,290 of 1,290 staves' bars
right. Golden gains it as an open set; the other sets' readings are the same files. The new tests
add 49 texts to golden's tests record (376 to 425), and the texts compiled go from 717 to 806 (those
49 and `synth`'s 40 readings); no old line changed. The golden before is kept beside it as
`before-synth-2026-12-13`.

### 15 Dec: what a bar's editor asks of the model (`words`)

`Edit::misfits` (where a voice misses its bar, and the operations that mend it) and
`Score::words` (a bar's syllables and words, each by what it is on) join `fm-score`. No reading
moves: 0 of 1,190 files differ from main's reader (gen, realopen, cpdl, synth), and `same.py`
says SAME on the golden frozen at 260ca07, which stands. No kept-back set was scored.

### 20 Dec: two words set with their space squeezed out (`far-away-words`), and `r17` joins `realopen`

A bass line of the Shorchor edition of Maria Lindsay Bliss's "Far away" sets "have reach'd" in
one string with the space gone and the "r" drawn 0.06 of the size back over the "e"; the reader
gave "havereach'd" and left a note without a word. A letter drawn back into the one before it
inside one string now breaks the word where the document draws that pair side by side elsewhere
(`words.rs`; a kerned pair such as "Ye" stays whole). The fix has a unit test of made-up letters.

Measured: against main's reader (d140139), `against.py` over the sets before the PDF was added says
SAME: 0 of 1,190 files differ (gen 894, realopen 15, cpdl 161, synth 120); no reading in the sets
changed. `same.py` at main said SAME before, on the golden frozen at 260ca07.

The PDF the change was made for is added to the open set `realopen` as `r17` (Finale; the
edition's own notice reads "Edition and engraving (c) 2021 SHORCHOR ... may be freely distributed,
duplicated, performed and recorded under the terms of use", and the owner allows it in the open
set). It has no MusicXML key, so it is read and held by hash (as `realopen` is) and not scored. Its
one changed line: the bass, "They havereach'd _ a fair- er" became "They have reach'd a fair- er"
(`against.py` over realopen with `r17`: 1 reading differs, 3 files of 18, `r17`'s; the other 15
are the same, and the staves' bars right, wrong and unread are the same, 721, 14 and 6). Not mended
and not looked at further: its bar 72 has a grace note after the bar's last note and an accidental
that none of the notes took, so 6 staves' bars of its 77 are left unread and said so. Golden was
frozen again for `r17` alone: the other 1,190 files and the texts are the same lines; the golden
before is kept beside it as `before-far-away-2026-12-20`. No kept-back set was scored.

### 28 Dec: LilyPond's endings, their numbers set in its music font (`lilypond-endings`)

LilyPond sets an ending's "1." in its music font, and the reader looked for the number among the
page's words only: the endings were lost with no notice, and the score played through both. Its
small digits, and the stops, commas and hyphens among them, are now read as an ending's number
where they stand by a bracket (`1.2.` and `1.-3.` as lists).

Found on Mutopia 1326 (Bach, BWV 675; LilyPond 2.10; CC BY-SA 3.0): it played 1-20, 3-50 (68
bars) and now plays 1-20, 3-18, 21-50 (66), as printed; no note of it changed. Mutopia 1577
(BWV 1046, second movement; no endings) reads as before.

Measured: 0 of 1,193 files differ from main's reader (gen 894, realopen 18, cpdl 161, synth 120),
and `same.py` says SAME on the golden as it stands. So no score of the open sets has such an
ending: the fix is held by its unit tests alone until 1326 joins a set. No kept-back set was
scored. Known and not mended, on the same two: 1326's bar 12 (upper staff) is left unread, and
bar 13 with it by a tie; 1577's instruments' names are lost, and some of its tempo words are read
as lyrics.
### 28 Dec: what else the two Bach samples showed (`bach-samples`)

Four faults, a commit each, on Mutopia 1326 (organ) and 1577 (orchestra), both LilyPond 2.10:

- A third voice's lone note, set a head's width aside of the one it sounds with, left its bar
  unread, and the next with it by a tie. It is read, after every other way of reading the bar has
  failed (tried sooner, it took a bar of the work set from a tuplet with no number printed).
- The parts' names were taken from the last full system; many programs print them at the first
  only. A name on several lines is read from the top, and a word its kerning parted is joined.
- The last two staves of a system whose barlines run through it, with no brace drawn, were taken
  for a piano. Where each has its own name beside it they are two parts.
- "Adagio e sempre piano." under an oboe counted as four words sung. A tempo's words do not.

1326: all 50 bars read (two were not). 1577: twelve parts named as printed, no piano, no lyrics;
its notes the same in all 470 of its staves' lines.

Against main's reader, in staves' bars: gen 50,570 to 50,572 right, wrong 103 as before; realopen
721 to 722, wrong 14 as before; cpdl 12,177 to 12,178, wrong 255 as before; synth unchanged. No
song has more wrong. Most of the files that differ do so in their parts' names alone. In c39, c45
and 0250 a choir's two low voices were a piano and are voices now; in c39, which has bars at 76,
242 and 248 that do not add up in its time as read, some staves half read with blank time are
now left unread. The golden is to be frozen again at the merge. No kept-back set was scored.

Not mended: a name printed for each of two joined staves and no more ("T." and "B.", a voice and
a guitar) is still a piano's, its name the two together (0132, 0194, c16, c42).

Three more, a commit each, found by setting the two readings beside their pages:

- A tie over the next system's top staff was a slur between two notes of this one's last staff
  (1326, bars 2 and 12). A curve in the gap is the system's whose heads its ends lie nearer.
- A slur drawn to a system's end was taken to run on, and was left out where nothing in the next
  system went on with it (1577, bar 31, three of them). Where it stops over the staff's last note
  it ends there.
- "Creative Commons Attribution 3.0" at a page's foot was the last staff's words (1577, bar 7).

Against the reader before them, no staff's bar moves in any open set. Of the slurs' starts and
ends, the ones not in the key: gen 388 to 343, realopen 51 to 18, cpdl 143 to 130; the right ones
as before (36,340, 307, 1,679). Two of gen's (0236, bar 68) go from "wrong staff" to missing: the
slur read there was the system above's, and the piano's own had not been read.

Merged the same day. Both PDFs join the open set `realopen` as `r18` (1326, Bach's BWV 675, CC
BY-SA 3.0) and `r19` (1577, CC BY 3.0), LilyPond's; with no MusicXML key they are held by hash and
not scored. Golden was frozen again: 203 readings of the 397 before moved (gen 172, realopen 3,
cpdl 28, synth none), most of them in their parts' names alone, and `r18` and `r19` are new; the
tests' texts are the same lines, and the texts compiled go from 807 to 809. The golden before is
kept beside it as `before-bach-samples-2026-12-28`.

Gen's lyrics go from 50,206 syllables right to 51,227 of 53,152, with 1,761 extra to 1,865: the
tenors and basses that were a piano's hands (0111, 0117, 0241, 0243, 0244, 0250, 0251, 0257) have
their words. Not mended: a playing word over such a voice's staff is left out, where the piano's
had it ("dolce" twice in 0241, "sempre" once in 0243).
## Where it stands (round 9: pedals, slurs and ties; 1 Dec)

| | working | kept back | fresh | fresh2 | real |
| --- | --- | --- | --- | --- | --- |
| right | 98.8% | 98.2% | 96.8% | 97.9% | 73.0% |
| unread, and said so | 1.0% | 1.3% | 2.0% | 1.4% | 1.1% |
| wrong | 0.2% (103) | 0.5% (164) | 0.5% (260) | 0.4% (211) | 6.4% (162) |
| in a score refused whole | 0% | 0% | 0% | 0.2% (1 score) | 19.5% (2 scores) |
| staves or bars counted otherwise | 0 | 9 bars | 0.8% (1 score) | 24 bars | 0 |
| of the bars given as read, right | **99.80%** | **99.49%** | **99.54%** | **99.57%** | 91.96% |
| scores whole and right | 153 | 94 | 121 | 112 | 7 |

The marks that are not notes, in the same bars (of the key's marks, the share the reading has
right, on the right staff; the fresh sets' counts read, never their bars):

| | working | kept back | fresh | fresh2 |
| --- | --- | --- | --- | --- |
| pedal | 97.6% of 2,719 | 98.9% of 1,858 | 98.9% of 2,060 | 97.9% of 3,545 |
| slurs | 97.4% of 37,292 | 96.3% of 24,660 | 97.4% of 37,996 | 97.9% of 36,388 |
| ties | 96.6% of 9,225 | 95.5% of 6,022 | 95.7% of 9,890 | 95.3% of 8,578 |
| grace notes | 97.4% | 98.7% | 97.3% | 97.9% |
| articulations | 95.1% | 95.8% | 92.8% | 91.2% |
| lyrics (syllables) | 94.4% | 94.1% | 96.1% | 96.6% |
| tuplets | 91.2% | 94.0% | 91.8% | 95.2% |
| dynamics | 87.7% | 87.4% | 89.6% | 93.9% |
| hairpins | 84.9% | 87.1% | 86.2% | 86.2% |
| fermatas | 69.1% | 65.2% | 66.3% | 60.6% |
| words (directions) | 55.8% | 56.2% | 58.2% | 59.9% |

Fermatas and words are now the weakest marks: a fermata over a rest is often lost, and directions
are split, merged or put on the other staff.

Since then (branch `fmn-gaps`, working set only, the other sets not scored again): the compiler
writes the fermata on a whole bar's rest (`R-fermata` had compiled and lost it), so the working
set's fermatas are 70.9% right (919 of 1,296, from 895); an articulation or ornament read over a
staff of rests alone is no longer written (3 fewer written where none is printed). The notes are
as they were: 99.80% of the bars given as read right, 103 wrong.

On the MuseScore sets, about one staff's bar in 200 to 250 that the reader gives as read is wrong.
The fresh set's extra unread bars are in scores that leave empty staves out of some systems: where
nothing on the page says which parts a short system shows, its bars are left unread.

The real set (Dorico, capella and web exports) is small, and three scores make most of its
figure: one capella score reads a bar more than its key, which puts every later bar out of line
(154 of the 162 wrong), and two PDFs are refused as having no staff lines (a web export that may
draw its staves as filled rectangles, and a browser's print). Without the first, 8 bars are wrong
of 1,851 read (99.6%). The eight Dorico PDFs give 1 wrong and 3 unread bars of 832.

Before that set there were six library PDFs with the MusicXML their program exported beside
them (four songs, two in two keys, 607 staves' bars). The faults they showed when first compared (a key signature's last flat taken for the first note's,
an accidental not carried to the staff's other voice, a note on one staff's ledger lines given
to the other, and others) were the first mended, and all 607 were then read right.

## How it got there

Each step is a round of work merged into main; the figures are right / unread / wrong and, in
bold, of the bars given as read, right. The kept-back set was scored at the end of each round
only.

| when | step | working | kept back |
| --- | --- | --- | --- |
| 29 Nov | first measured | 47.5 / 1.7 / 2.9, **94.3%** (43% of bars in scores refused whole) | |
| | a bar it cannot read left as a flagged rest instead of refusing the score | 76.4 / 3.8 / 5.0, **93.9%** | 73.3 / 3.8 / 3.1, **96.0%** |
| | four fixes: a key for each staff, clefs and parts, a timing check, older fonts | 92.5 / 5.2 / 0.7, **99.27%** | |
| | the measure pairs bars by content | 93.9 / 5.2 / 0.7, **99.26%** | 93.6 / 5.5 / 0.8, **99.18%** |
| round 3 | empty staves, two voices, tuplets; a staff's own time signature, ties into another voice and other `.fmn` features | 97.4 / 2.1 / 0.4, **99.57%** | 97.0 / 2.2 / 0.8, **99.23%** |
| round 4 | a voice passing between a part's staves; doubts kept only where they catch more wrong than they cost right; held ties, marks paired across voices | 98.1 / 1.4 / 0.3, **99.70%** | 97.6 / 1.8 / 0.6, **99.41%** |
| round 5 | tuplets shared between staves, blank time inside a tuplet; ties into close chords; voices told apart by place | 98.5 / 1.1 / 0.2, **99.76%** | 97.9 / 1.6 / 0.5, **99.46%** |
| round 6 | bars running on over a system's end; LilyPond's and MuseScore 1's fonts; systems that leave staves out; repeats read from the bars that print them again; a spacing solver for bars the rules leave; lines of dashes, arpeggios, cue-size notes | 98.8 / 1.0 / 0.2, **99.77%** | 98.1 / 1.3 / 0.5, **99.47%** |
| round 7 | a choir's joined staves are voices, not a piano; dots two voices' notes share; a split unison's accidentals; ties past another voice's note | 98.8 / 1.0 / 0.2, **99.79%** | 98.2 / 1.3 / 0.5, **99.47%** |
| round 8 | the review (below); no reading changed | same | same |
| round 9 | pedals under the system they belong to; slurs and ties by the height of their ends (below); marks measured | 98.8 / 1.0 / 0.2, **99.80%** | 98.2 / 1.3 / 0.5, **99.49%** |

The fresh set, scored before and after the rounds that followed its making:

| | fresh | fresh2 |
| --- | --- | --- |
| before round 6 | 96.3 / 1.4 / 1.4, **98.52%** (834 wrong) | |
| after round 6 | 96.9 / 1.3 / 0.9, **99.04%** (544) | |
| before round 7 | | 97.9 / 1.5 / 0.4, **99.55%** (219) |
| after round 7 | 96.7 / 2.0 / 0.5, **99.52%** (268) | 97.9 / 1.4 / 0.4, **99.56%** (215) |
| after round 9 | 96.8 / 2.0 / 0.5, **99.54%** (260) | 97.9 / 1.4 / 0.4, **99.57%** (211) |

Over rounds 6 and 7 the fresh set's wrong bars fell from 834 to 268, nearly all in the six scores
that leave empty staves out of some systems; the other scores' wrong bars, about 210, hardly
moved. In round 7, 276 bars stopped being wrong and 370 more were left unread: where a short
system's parts cannot be told apart, the reader now says so instead of guessing.

**What the rounds taught.**
- Rules about what the page shows carry over to songs nobody tuned on; fixes made cause by cause
  for one set do not. Round 3's wrong-bar gain on the working set did not reach the kept-back
  set; rounds 4 and 5, made of general rules, did.
- Two sets drawn the same way can both miss a fault a third meets often: the tail is in whole
  scores (systems that hide staves), not in bars.
- After round 5 nothing left on the working set has a pattern bigger than a few bars. About a
  third of its remaining wrong bars are the key's own (an ornament written out and hidden, a note
  under another's head) and a sixth are lengths nothing on the page shows.
- Doubt signals built afterwards (a classifier over the reader's features, a bar read twice in
  repeats, the spacing solver's verdict) did not catch wrong bars: the reader is wrong
  consistently where it is wrong.

## The pedal (round 9)

By the marks' measure; the notes' figures did not move.

| | working | kept back |
| --- | --- | --- |
| the key's pedal marks, in bars given as read | 2,719 | 1,858 |
| right, before | 2,123 (78.1%) | 1,365 (73.5%) |
| right, after | 2,654 (97.6%) | 1,838 (98.9%) |
| missing | 523 to 64 | 471 to 20 |
| extra | 83 to 27 | 76 to 26 |
| on the wrong staff | 73 to 1 | 22 to 0 |
| right, at another time in the bar | 447 to 146 | 187 to 43 |

The signs had been looked for no further than eight spaces under a system; MuseScore sets the
row clear of the lowest ledger lines, often further down, and a whole system's pedal was lost.
A sign is now the system's it stands under, down to the next system, and the staff's it stands
under; `(Ped.)` at a system's start is no second press; a sign at the size of words (`senza
Ped.`) is words; and each mark is written at the time of the note over it, on whichever staff
that note is, into blank time where its own staff has none. What is left on the working set is
mostly the key's and not the page's: pedals the key has that are not printed (two that overlap
print as one), a star that MuseScore moves right of the next `Ped.` and so into the next bar,
and a pedal the key ends on the other staff. With every bar of a system read, the audit finds
no system of the working set whose printed pedal signs are not all written.

## Slurs and ties (round 9)

The marks measure put slurs first among its faults: one slur's end in seven was missing and as
many again were written where none is printed. A curve had been kept as its bounding box alone;
it now keeps how high its two ends stand, and most of the rules below read that
(`docs/pdf-import.md` says them in full). Before and after, in the staves' bars given as read
(of the key's: right, missing; extra: the reading's alone; the kept-back set scored once, at
the end):

| | working: slurs | ties | kept back: slurs | ties |
| --- | --- | --- | --- | --- |
| before: right | 31,797 of 37,292 (85.3%) | 8,614 of 9,225 (93.4%) | 20,626 of 24,658 (83.6%) | 5,620 of 6,024 (93.3%) |
| missing / extra / wrong staff | 5,370 / 2,038 / 125 | 611 / 343 | 3,957 / 1,240 / 75 | 404 / 364 |
| after: right | 36,335 (97.4%) | 8,910 (96.6%) | 23,743 of 24,660 (96.3%) | 5,752 of 6,022 (95.5%) |
| missing / extra / wrong staff | 905 / 387 / 52 | 315 / 213 | 907 / 296 / 10 | 270 / 263 |
| notes: wrong bars | 106 to 103 | | 168 to 164 | |

What was wrong, in the order mended (working set, slur ends right after each):

| cause | right |
| --- | --- |
| as measured | 31,797 |
| an end hung on the note inward of its own: it is by the note it stands over, at the heads' middle or the stem | 33,969 |
| a tie that lands on no note dropped, and the slur it was with it (a figure back to its first note; F sharp to F natural) | 34,934 |
| a grace note's slur too short to count | 35,400 |
| a slanting curve between two notes of one pitch read as a tie | 35,581 |
| a slur from one staff of a piano to the other closed on the staff it left | 35,893 |
| over a system's end: flat slurs read as ties and long ties as slurs, the curve given to the wrong staff, a slur begun before the system's last bar left out | 36,335 |

(The first two were mended in turn with one another, and the fifth and sixth; each is given
its own share.) Ties gained most from three smaller rules: the head a tie belongs to is on the
curve's own side, the note it reaches may be set a head's width aside, and a whole note's tie
over a system's end is one (8,635 to 8,853 right), and from the curve's staff being chosen by
the ends that are at notes (to 8,910).

Still wrong on the working set: about 190 slurs between two neighbouring notes of one pitch,
which the page draws exactly as ties (told apart by nothing the reader has found); about 200
ties missing and 100 read as slurs, mostly in chords where a tie stands nearer a neighbour's
head; slurs over a system's end whose two halves the reading does not join (about 100); slurs
the key hangs on a rest (an entry slip; the scorer pairs them with the nearest note); and the last hundred or so ends on the
wrong one of two voices' notes.

## Other engravings

The fresh set's first 100 songs (17,899 staves' bars) engraved again with a style file each
(`measure.py engrave STYLE`, `tools/measure/styles`), as measured in round 6:

| style | right | wrong | unread | of read, right |
| --- | --- | --- | --- | --- |
| as first engraved (Leland, 1.75 mm staff space) | 98.0% | 39 | 312 | 99.78% |
| Bravura | 97.9% | 40 | 330 | 99.77% |
| Emmentaler | 97.9% | 36 | 335 | 99.80% |
| Petaluma (handwritten) | 97.8% | 73 | 322 | 99.58% |
| tight (notes 0.05 space apart, 7 pt words) | 97.2% | 82 | 417 | 99.53% |
| small (A5, 1.3 mm) | 98.0% | 45 | 310 | 99.74% |
| large (9 by 12 in, 2.2 mm) | 97.8% | 42 | 354 | 99.76% |

Font, page and staff size hardly matter. The three faults these showed (an accidental set close
after the clef in Petaluma, a head touching the stem before it when set tight, and a chord's
sharps after the clef taken for a key signature) were then mended, the first two in part.

## The library

About 2,800 PDFs, 2,100 of them scans. Of the 647 engraved, 102 use SMuFL fonts and 545 older ones
(about 260 Sibelius's, most through Windows' PDF printer; 64 Doremi; about 50 capella; 30
Finale). How many give a score:

| when | give a score | of SMuFL | of older fonts |
| --- | --- | --- | --- |
| 29 Nov, morning | 85 | | |
| 29 Nov, evening | 451 | 99 | 352 |
| after round 5 | 464 | 100 | 364 |
| after round 6 | 519 | 100 | 419 |
| 5 Dec: ink checks, pictures, outlines | 583 | | |

None takes over five minutes (whole opera anthologies take two to four). On 5 Dec, of the 655
that are not scans, 583 give a score (520 the survey before; none that read then is refused now).
Of the 72 refused, 13 are in a music font the reader still has no table for (one is a syllabus, not
a score), 29 have too many unread bars to read without a person (the review reads all of them), 14
a staff with no clef found at its start, 7 are not PDFs it can open, 6 have no barlines and 3 a time
signature it cannot make out.

The older fonts have no answer keys. The same song printed in two keys is compared instead,
rhythm to rhythm and pitches a constant interval apart (`tools/measure/pairs.py`); with the
reader of round 6:

| music font | pairs | staves' bars | agree |
| --- | --- | --- | --- |
| Sibelius's through Windows' printer (names taken away) | 55 | 6,056 | 97.1% |
| Opus (Sibelius) | 21 | 3,010 | 98.1% |
| unnamed TrueType (one song in three keys) | 9 | 1,418 | 65.9% |
| SMuFL | 7 | 801 | 97.9% |

A difference is one reading's fault or the two printings' (one song's printings differ in their
clef changes); agreement is no proof.

**Pictures (4 Dec).** Musicnotes draws its glyphs as images, and none of the 42 library PDFs that
do gave a score; now 41 do (the last draws no pictures: it is bare outlines). Their 49 pairs,
10,297 staves' bars compared: rhythm 0, step 0, accidental 0, octave 844, unread 28 (91.8% agree).
Every octave difference looked at is the printings': a song's voice set at F4 in C minor and at A3
in E minor, under the same treble clef. Reading them found a reader bug that was not theirs: a
system's bars were read by its first staff's space, so a small staff above full-sized ones (a cue,
a voice) read every pitch off; each staff is now read by its own where it differs by more than a
tenth. The MuseScore sets read exactly as before.

**Outlines (4 Dec).** Of the 19 library PDFs that print their music font as bare outlines, none gave
a score; now 14 do, about 2,500 staves' bars with some 125 (5%) left unread, most as bars that do not
add up or a key signature not made out. No song among them is printed in two keys, so they have no
pairs; read by eye, Someone Like You's opening is right note for note. Of the 5 refused, 2 have a
staff with no clef found (Carmina Burana, an anthology), 2 no music the reader knows, and one too many
unread bars. They have no words: their text is outlines too.

## Choir scores with unnamed voices (1 Jan 2027)

One licensed score (Sibelius 6 through a Mac's PDF; treble voices dividing into three to six, piano,
no voice named, staves left out) read with 342 staves' bars unread. Now none is: 3,883 notes for
2,026, 2,100 syllables for 452 (a line several voices sing counts once for each). What was missing: which voices a short system shows when none has a
name (taken as the top ones, said in a notice; refused where the page speaks against it); Type 1
music fonts told apart; the circled x head, runs of 9, 12 and 35, wavy slides, pedals with no sign;
a dynamic, hairpin or direction set nearer the staff or system below; syllables set touching; tempos
in words alone (a number of the reader's own, no `!`).

The choir's unison, one staff marked "unison" or printed up to "3-part split", was the top voice's
alone, the others resting: it is now written for each (`together.rs`), and a voice the next system
does not show is out from where the choir divides. Of three voices with the middle one left out, the
lower is known by its figure going on in the third staff. Who of six sings which of three or four
staves is read from where each has its own (`shared.rs`): five bars there go 1+2, 3+4, 5+6 note for
note, and in the four staves the top two are alike in 8 bars of 12, so it is the top pair that
divides. A notice says it; a score with no such passage keeps the top voices. Accents and dots past halfway
to the next staff are the note's they stand by (`beside.rs`).

Main's reader to this one, on the sets that may be looked into (staves' bars):

| set | right | wrong | unread |
| --- | --- | --- | --- |
| gen | 50,572, the same | 103, the same | 485, the same |
| cpdl, its keys mended | 12,225 to 12,301 | 208 to 202 | 1,582 to 1,512 |
| ficta (new) | 1,063 to 1,796 | 733 to 0 | 4, the same |
| realopen | 722, the same | 14, the same | 5, the same |
| synth | 1,290, the same | 0 | 0 |

Marks on gen: dynamics right 4,639 to 4,892,
tuplets 4,913 to 5,357, words 2,143 to 2,380, hairpins extra 353 to 152, articulations
11,348 to 11,804 (extra 181 to 5). Lyrics lost 3 of 51,227.

**Signs printed over their notes** (an editor's musica ficta). Two faults: the natural of Sibelius's text
font was not known (c15, c17); and the sign was carried to the bar's later notes, as one beside a note is.
It is the one note's (`Ev::over`): c15 prints it again over each note it alters. The real scores hid
that fault, their repeated notes each having a sign. A sign by the staff over a low note is now its too. The open set
`ficta` was made for it (`tools/corpus/ficta.py`: 60 scores drawn by MuseScore, 927 such signs, and 248 over
or under notes they do not alter, a trill's, a chord symbol's, a figured bass's: none of those is taken).
What it does not show: how Finale, LilyPond and Dorico set such signs; the real ones are Sibelius's, and one
MuseScore's.

**Seven cpdl keys were wrong and are mended** (`tools/corpus/mend_keys.py`; the corpus's `sets/cpdl/KEYS.md`
names each bar, and the keys as fetched are kept). Sibelius's export leaves the dot or the triplet off all but a chord's first
note (c07, c08, c09, c11, c12, c20), c09's triplets were rounded, and c17 had an incipit for a first
bar. 50 bars counted wrong were the key's. What is mended is where a key contradicts itself or the page,
never where a reading does.

Known and not mended: in c11's first system, where each staff has an incipit of the old clef before it, the
staves are paired wrongly (bars 1 to 5).

An upbeat the page counts as bar 1 (its later systems' numbers say so) is numbered 1, not 0: 17 scores (15 in
gen, c07, c51), each now as its key. Against main, no bar that was right is wrong; the bars a list of wrong ones
newly names are these scores', one number on.

Three sets were added to the private corpus: `ficta`, `treble` (24 scores made by `tools/corpus/treble.py`: all
5,964 staves' bars right) and `choral` (16 real scores, no keys). Of the 16, 9 read whole; the
others leave 3 to 170 bars, most of them short systems whose voices nothing on the page tells.
Not scored on the kept-back sets: `held.py` scores a commit, and this was not one yet.

### No bar left blank: a best guess, flagged (1 Jan 2027)

A bar the reader was not sure of was left as a rest. It is now given as the best guess at it and
listed as before (`Unread::guessed`; `guess.rs`), so a person mends a bar that has its notes. Guesses
are counted as unread, right or wrong. Against main's reader of 28 December, so with the two entries'
work above:

| | `cpdl` before | `cpdl` after | `gen` before | `gen` after |
| --- | --- | --- | --- | --- |
| staves' bars right | 12,225 | 12,528 | 50,572 | 50,572 |
| wrong | 208 | 197 | 103 | 103 |
| unread | 1,582 | 1,294 | 485 | 485 |
| of them guessed | 0 | 1,290 | 0 | 467 |
| guesses right in every note | | 1,009 | | 174 |
| left blank | 1,582 | 4 | 485 | 18 |

- **No bar that was right is wrong now.** One that was unread is (`c51` bar 90, one accidental).
- **Which voices a system shows**, where it leaves staves out and does not say: those with its
  staves' clefs, then about as high, then the top ones. Most of `cpdl`'s guesses are these.
- **Also read now**: a square breve; a soprano staff of `c51` whose lines' spacing fell either side
  of a rounding. A longa is a guess: it is held for longer than its bar.
- **Still blank**: bars with no note of their own (the notes are beamed with the part's other staff
  and written there, or the bar holds rests that do not agree with the other staves).
- **Known and not mended**: `c08`'s systems are paired one staff off; `c28`, `c29` and `c30` have
  figured bass whose numbers are taken for tuplets; `c34`'s sixth staff slips a bar; `c14` is chant. A time signature that
  alternates, misread as one (33/42), leaves its bars no guess that fits.

Merged the same day, and golden frozen again: 341 readings of the 399 before moved (gen 281, realopen
6, cpdl 50, synth 4), most in their parts' names, tempos and words; the texts compiled go from 809 to
812. The golden before is kept beside it as `before-luna-2027-01-01`. The laws found one fault on the
way: a sextuplet, now written 6 in the time of 4 as it is printed, was read back as 3 in the time of
2.

**The kept-back sets** (`held.py`), scored on this main (05876f4) and, for a baseline, on the one
before (b795365); this was done after the push, and from now on is done before it (`CONTRIBUTING.md`):

| | right | wrong | unread | of the bars given as read, right |
| --- | --- | --- | --- | --- |
| `cpdlheld` | 12,509 to 12,556 | 381 to 333 | 896 to 897 | 97.04% to 97.42% |
| `realheld` | 1,390, the same | 158, the same | 25, the same | 89.79% |
| `held` | 31,684 to 31,687 | 162 to 160 | 403 to 402 | 99.49% to 99.50% |
| `fresh` | 56,106 to 56,477 | 282, the same | 1,136 to 765 | 99.50% |
| `fresh2` | 48,743 to 48,742 | 213 to 211 | 693 to 696 | 99.56% to 99.57% |

Three scores have more wrong bars than they had: `cpdlheld`'s h36 (61 to 64, with 2 more right) and
h48 (4 to 5, with 1 fewer right), and `fresh`'s 0167 (2 to 4, with 358 more right). They are not
reproduced elsewhere yet.

## The review: what is left to a person

A bar left unread can be put to a person with the readings the reader could make of it
(`fm_vector::read_pdf_review`). Measured in round 8:

| | working set | the 135-song diag set |
| --- | --- | --- |
| questions a score: mean / median / 90th percentile | 1.6 / 0 / 5 | 2.3 / 0 / 6 |
| scores with none | 55% | 53% |
| the right reading among the choices | 34% | 37% |
| choices a question | about 3 | about 3 |

On the library: SMuFL PDFs mean 1.2 questions (median 0, 90th percentile 2); older-font PDFs mean
16.9 (median 1, 90th percentile 28; a few large books make the mean). Where the right reading is
offered, the reader's own first choice is it 84% of the time; a small, fast vision model shown the
bar and the choices did worse (it answered 29% and was right on 62% of those), so no model is
used. For the two thirds of questions whose right reading is not offered, and the wrong bars a
person finds by ear or eye (about one a song; the choices offered for a flagged bar hold the
right one 11% of the time), the bar is entered by hand.

A bar given as read is asked too (kind `ink`) when some of its printed ink is in none of its notes:
a stem no head on the page hangs from, a beam across two of its notes' stems that no note took, a
flag on no stem or on a note whose length took none (`doubt::INK_*`). On the working set this asks
63 of 47,040 read staff-bars, 3 of them among its 96 wrong ones: the reader's wrong bars are mostly
ink read the wrong way (two voices' notes on one stem), not ink left over. It is kept for glyphs
the reader may not know, where a mark it misses leaves its ink unused.

## Speed

Most PDFs read in under 150 ms natively (median about 80 ms with the review). Large books take
longer: whole opera anthologies two to four minutes. Round 6
had doubled the anthologies' time (a second pass for repeats compiling the whole score twice a
system); round 7 made the check incremental and they went from 323 s to 130 s, every reading the
same.

## Known and not mended

- A system after a short one that leaves staves out, where two staves are set alike ("Soprano"
  over "Soprano II"): left unread.
- One fresh-set score is read with three staves where it has four.
- Notes passing between a part's staves that the key puts on the other staff, a second voice
  never parted out, tuplets without a printed number: most of the unread bars, and the questions
  with no right choice.
- Music fonts drawn as pictures or bare outlines; PDFs whose staves are not lines.
