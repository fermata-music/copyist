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

1. **Before**: `python tools/same/same.py GOLDEN` at `main` says SAME. If it does not, `main` has
   moved without its check: find the merge that did it and settle that first.
2. **The change alone, against main**: build main's reader in a worktree, then in the change's
   tree `python tools/same/against.py GOLDEN MAIN_READER`. It names every reading that differs
   and gives the counts both ways. Several pull requests are each read alone, then all together.
3. **Every reading that differs is accounted for**:
   - in the working set or an open set, by looking at it: the bar, before and after, against the
     key;
   - in a kept-back set, by its counts alone. A kept-back bar that goes wrong, or from unread to
     wrong, is reproduced on the working set or in a test before anything is looked at; where it
     cannot be, the merge says so, with the counts.
   - A bar that was right and is now wrong stops the merge. A bar that was unread and is now
     wrong is worse than it looks: an unread bar says so, a wrong one does not.
4. **The PDFs the change was made for are added to a set** (an open one: they have been tuned
   on), with the edition's MusicXML as the key where there is one. What a contributor measured
   is measured again here.
5. **Merge** (`Merge BRANCH into main: what it does`, the counts in the body), **freeze golden
   again** where readings moved (the old one kept beside it, dated), and write the day's entry in
   `docs/quality.md`: what moved, in which sets, and what is known and not mended.
6. **After**: `same.py GOLDEN` at the new `main` says SAME.

A merge made where the sets are not at hand (a cloud session, a phone) is a merge of docs, tests
or tools only. A change to `crates/` waits for the check.

## The sets

`docs/quality.md` lists them and what each may be used for. Two rules hold for all of them:

- **Kept back means never looked into.** Only counts and file names are read from a kept-back
  set; a fault found there is described, not fixed against it.
- **A set should be what people bring.** The generated sets are all MuseScore 4's engraving of
  songs for voice and piano. The sets of other people's PDFs (`cpdl`, `realopen`, `realheld`) are
  there for the other programs and the other music, in the proportions a real library has them
  (`docs/quality.md`, "The library"): a program or a kind of music with no keyed score in any set
  is one the reader is not measured on at all.
