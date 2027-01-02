# Contributing

A PDF copyist gets wrong, with a fix or without one, is the most useful thing to send.

## A pull request

- **One fault, one pull request**, with a unit test that fails without the change. A test is made
  of made-up notes and no lyric text: no part of a score that is someone's edition goes into the
  repository (`.gitignore` keeps PDFs and MusicXML out).
- **Say which PDF showed it and where it can be had** (a CPDL, IMSLP or Mutopia page, the edition's
  number, the program that wrote it if you know). A PDF that is free to share is added to the
  sets the reader is measured on, so the fault stays mended.
- **Say what you measured**: the bars and notes read before and after, and against what (the
  edition's own MusicXML, a second copy in another key, your eye).
- `cargo fmt --all`, `cargo clippy --workspace --all-targets` with no warnings, and
  `cargo test --workspace` are run on every pull request (`.github/workflows/ci.yml`), with a
  build of the reader for the browser.

A change may be narrowed when it is merged: the sets below often show a case a few test PDFs do
not. The merge says what was changed and why, and your commits stay yours.

## How a change is landed

The reader is measured on sets of PDFs with answer keys (`docs/quality.md`). They are copyrighted
and are kept outside the repository, so this check cannot run in CI: whoever merges runs it. The
frozen readings ("golden") are what the reader at `main` gives, always: `same.py` at `main` says
SAME. A merge that would leave it DIFFERENT is not pushed until golden is frozen again for it.

`GOLDEN` below is the golden of the sets worked on. The kept-back sets have a part in the last step
alone: they are scored by `held.py`, before a changed reader is pushed (see the sets).

1. **Before**: `python tools/same/same.py GOLDEN` at `main` says SAME. If it does not, `main` has
   moved without its check: find the merge that did it and settle that first.
2. **The change alone, against main**: build main's reader in a worktree, then in the change's
   tree `python tools/same/against.py GOLDEN MAIN_READER`. It names every reading that differs
   and gives the counts both ways. Several pull requests are each read alone, then all together.
3. **Every reading that differs is accounted for**:
   - by looking at it: the bar, before and after, against the key.
   - A bar that was right and is now wrong stops the merge. A bar that was unread and is now
     wrong is worse than it looks: an unread bar says so, a wrong one does not.
   - A bar the reader is not sure of is given as a guess and listed (`Unread::guessed`), not left
     blank. A guess counts as unread, right or wrong: never stop listing a bar to win a right one.
4. **The PDFs the change was made for are added to a set** (an open one: they have been tuned
   on), with the edition's MusicXML as the key where there is one. What a contributor measured
   is measured again here.
5. **Merge** (`Merge BRANCH into main: what it does`, the counts in the body), **freeze golden
   again** where readings moved (the old one kept beside it, dated), and write the day's entry in
   `docs/quality.md`: what moved, in which sets, and what is known and not mended.
6. **After**: `same.py GOLDEN` at the new `main` says SAME.
7. **Before the push**: where the reader changed, the merged `main` is scored on every kept-back set
   by `held.py`, against the line in the ledger of the `main` last pushed (a set with no such line
   has that `main` scored first). A major regression on any of them stops the push: fewer bars
   right, or more wrong, than a few scores' odd bars account for. Gather merges, so that a push is
   worth its line in each ledger. A push of docs, tests or tools alone needs no scoring.

A merge made where the sets are not at hand (a cloud session, a phone) is a merge of docs, tests
or tools only. A change to `crates/` waits for the check.

## The sets

`docs/quality.md` lists them and what each may be used for. Two rules hold for all of them:

- **Kept back means never looked into.** Only counts and file names are read from a kept-back
  set; a fault found there is described, not fixed against it.
- **Three kinds of set, three uses.**
  - *Worked on* (`work`, `open`: the working set, `realopen`, `cpdl`): opened, studied, tuned
    on. Its figure says the work was done, not that it holds elsewhere.
  - *Kept back* (`kept`: `held`, `fresh`, `fresh2`, `realheld`, `cpdlheld`): scored to confirm a
    finished body of work before it is pushed (not every merge: every look at a kept-back set is a line in its
    ledger, and a set has ten), by `python tools/measure/held.py GOLDEN SET` and no other way.
    It sets each score's counts beside the scoring before: a score with more wrong bars than it
    had is reproduced on a set that may be looked into, or in a test, before the work is called
    sound; where it cannot be, the day's entry says so, with the counts. It wants a
    committed tree, scores a commit once, prints counts (the set's, each program's, each score's
    by name), deletes the readings it made, and writes a line in the corpus's `ledger.tsv`. The
    ledger is part of the number: a set scored ten times is worn, and says so.
  - *Fresh*: when a kept-back set is worn, or a target is claimed, a new one is drawn and scored
    once. The worn set is then opened and joins the sets worked on. For CPDL the draw is
    `tools/corpus/draw_cpdl.js`, run in a person's own browser (CPDL asks its visitors to show
    they are people) with a new seed and the numbers `python tools/corpus/build_cpdl.py have
    SETS...` gives for both corpora, so that no edition is drawn twice; then
    `build_cpdl.py add DOWNLOADS PICKS.json SET PREFIX --kept` makes the set, blind to what its
    scores hold. The draw's picks file is kept with the set: it is the record of the draw.
- **Two corpora, two goldens.** The sets worked on and their golden are one private repository
  (`copyist-corpus`); the kept-back sets, their keys, their frozen readings and the ledger are
  another (`copyist-heldout`), which a session that works on the reader does not need and should
  not have checked out. `same.py` and `against.py` are run on the first, `held.py` on the second, whose
  `golden/sets.tsv` names its sets: it keeps no frozen readings to compare. A kept-back set that is opened
  moves from the second to the first, on a day `docs/quality.md` records, after the set that
  replaces it has been drawn and scored once; it never goes back.
- **What guards a kept-back set**: its folder holds a file `KEPT`, and with it `measure.py score`
  writes no table that names a bar's notes or marks. Nothing stops a person or an agent opening a PDF
  or a frozen reading: that is a rule, kept by not doing it, and by saying so when it happens.
- **A key is not always the truth.** The CPDL sets' keys are editors' exports. A score whose key
  counts other staves or bars than the PDF prints is left out of the figure by rule (the scorer
  says `misaligned`), not by looking; a key found wrong in an open set is recorded in
  `docs/quality.md` with how it was told, and the same rule is then applied blind to the
  kept-back set.
- **A set should be what people bring.** The generated sets are all MuseScore 4's engraving of
  songs for voice and piano. The sets of other people's PDFs (`cpdl`, `realopen`, `realheld`) are
  there for the other programs and the other music, in the proportions a real library has them
  (`docs/quality.md`, "The library"): a program or a kind of music with no keyed score in any set
  is one the reader is not measured on at all.
