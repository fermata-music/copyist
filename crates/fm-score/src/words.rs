//! The words of a bar, each by what it is on (`docs/design/score-model.md`): every syllable on
//! its note and every direction of words, as the model holds them, for an editor to put each
//! where it belongs and to retype it by id ([`crate::ops::Op::SetSyllable`],
//! [`crate::ops::Op::SetWords`]). Nothing is counted: the pairing of syllables with notes was
//! made once, when the text was parsed.

use crate::model::*;

/// A word of a bar: a syllable, or a direction's words.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    /// What it is on: a syllable its note (or chord), a direction its mark.
    pub of: WordOf,
    pub kind: WordKind,
    /// As printed: no escapes; an elision as its two syllables (`t_à`).
    pub text: String,
    /// The voice whose line holds it.
    pub voice: VoiceKey,
}

/// What a word is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordOf {
    Note(EventId),
    Mark(MarkId),
}

/// What kind of word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordKind {
    /// A syllable of verse `verse`; a hyphen follows it (`continues`), or an extender line
    /// (`extends`).
    Syllable {
        verse: u32,
        continues: bool,
        extends: bool,
    },
    /// Words above or below the staff (`"cresc."`), a line of dashes running on from them.
    Words { above: bool, dashes: bool },
    /// A tempo mark's words (`\tempo:"Andante"`); its number is not a word.
    Tempo,
    /// A rehearsal mark (`A`, `Verse`).
    Rehearsal,
}

impl Score {
    /// The words of bar `bar` (its index), in reading order: the parts top down, each staff's
    /// voices in turn, each voice's line as written, a note's syllables by verse. A part whose
    /// measure is closed ([`Measure::closed`]) gives none: it is not written anew, so its words
    /// are not retyped. A syllable or mark with no text (a held `_`, an empty `*`) is no word.
    pub fn words(&self, bar: usize) -> Vec<Word> {
        let mut out = Vec::new();
        for part in &self.parts {
            if part.measures.get(bar).is_some_and(|m| m.closed.is_some()) {
                continue;
            }
            for (voice, items) in part.voices(bar) {
                for item in items {
                    match item {
                        Item::Note(ev) => {
                            let Some(note) = self.notes.get(*ev) else {
                                continue;
                            };
                            for (verse, s) in &note.lyrics {
                                if s.text.is_empty() {
                                    continue;
                                }
                                out.push(Word {
                                    of: WordOf::Note(*ev),
                                    kind: WordKind::Syllable {
                                        verse: *verse,
                                        continues: s.continues,
                                        extends: s.extend,
                                    },
                                    text: s.text.clone(),
                                    voice: voice.clone(),
                                });
                            }
                        }
                        Item::Dir(d) => {
                            let (kind, text) = match &d.kind {
                                DirKind::Words {
                                    text,
                                    above,
                                    dashes,
                                } => (
                                    WordKind::Words {
                                        above: *above,
                                        dashes: *dashes,
                                    },
                                    text,
                                ),
                                DirKind::Tempo(text, _) => (WordKind::Tempo, text),
                                DirKind::Rehearsal(text) => (WordKind::Rehearsal, text),
                                _ => continue,
                            };
                            if text.is_empty() {
                                continue;
                            }
                            out.push(Word {
                                of: WordOf::Mark(d.id),
                                kind,
                                text: text.clone(),
                                voice: voice.clone(),
                            });
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::Op;

    const SONG: &str = "title: T\npart V \"Voice\" voice\npart P \"Piano\" piano\ntime 2/4\n\n\
        bar 1\nV: a4/4 _\"cresc.\" b4\nV lyrics: Blue skies\nV lyrics2: Grey *\nP.1: c5/2\nP.2: c3/2\n\n\
        bar 2\nV: \\tempo:\"Slower\" c5/4 d5\nV lyrics: smil- ing\nP.1: R\nP.2: g2/2\n";

    fn words(bar: usize) -> Vec<(String, WordKind)> {
        let (s, _) = crate::fmn::parse(SONG).unwrap();
        s.words(bar).into_iter().map(|w| (w.text, w.kind)).collect()
    }

    #[test]
    fn a_bars_words_are_its_syllables_and_its_directions_in_reading_order() {
        let syl = |verse, continues| WordKind::Syllable {
            verse,
            continues,
            extends: false,
        };
        assert_eq!(
            words(0),
            [
                ("Blue".to_string(), syl(1, false)),
                ("Grey".to_string(), syl(2, false)),
                (
                    "cresc.".to_string(),
                    WordKind::Words {
                        above: false,
                        dashes: false
                    }
                ),
                ("skies".to_string(), syl(1, false)),
            ]
        );
        assert_eq!(
            words(1),
            [
                ("Slower".to_string(), WordKind::Tempo),
                ("smil".to_string(), syl(1, true)),
                ("ing".to_string(), syl(1, false)),
            ]
        );
    }

    #[test]
    fn a_word_is_retyped_by_its_id_and_only_its_measure_is_written_anew() {
        let (mut s, _) = crate::fmn::parse(SONG).unwrap();
        let w = s.words(1).into_iter().find(|w| w.text == "smil").unwrap();
        let WordOf::Note(ev) = w.of else {
            panic!("a syllable is on its note")
        };
        let mut edit = s.edit();
        edit.apply(Op::SetSyllable {
            ev,
            verse: 1,
            text: "smell".into(),
        })
        .unwrap();
        assert_eq!(edit.commit().unwrap(), [1]);
        let now: Vec<String> = s.words(1).into_iter().map(|w| w.text).collect();
        assert_eq!(now, ["Slower", "smell", "ing"]);
        // the hyphen is the syllable's, kept
        assert!(matches!(
            s.words(1)[1].kind,
            WordKind::Syllable {
                continues: true,
                ..
            }
        ));
        let dir = s.words(1)[0].of;
        let WordOf::Mark(dir) = dir else {
            panic!("a tempo's words are its mark's")
        };
        let mut edit = s.edit();
        edit.apply(Op::SetWords {
            dir,
            text: "Much slower".into(),
        })
        .unwrap();
        edit.commit().unwrap();
        assert_eq!(s.words(1)[0].text, "Much slower");
    }
}
