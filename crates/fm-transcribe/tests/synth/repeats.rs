//! Synthetic songs for voice and piano whose repeat's endings are numbered for as many passes as
//! the verses at the jump's target ask, or for one more (a songbook's "1, 2" then "3" before a
//! D.S. al Coda that brings the first verse's bar round once more). Invented tunes and words:
//! nothing here is anyone's edition.
//!
//! [`grid`] is the generated category: every shape of V verses (2 to 5) and a last ending
//! numbered k within one of V (2 to 5), with no jump, a D.S. al Coda or a D.C. al Coda, and the
//! disagreeing shapes again with a verse named at the jump; time signature and key change from
//! song to song. [`FIXTURES`] are the seven songs of `tests/repeats/`.
//!
//! What a person would sing is decided by [`meant`] from the song's shape, not by the reader's
//! rule:
//!
//! - With a D.S. or D.C. back into the repeat and V verses at its target (V of 3 or more), where
//!   the endings are numbered for V or more passes, each verse is sung once: the repeat is taken
//!   V-1 times, then the last ending, and the jump brings the target round for the last verse.
//! - Where the page names a verse at the jump ("sing verse 1"), the numbers stand.
//! - Otherwise (no jump, two verses, or numbers one short of the verses) the numbers stand.
//!
//! Shared by the test `synth` and the example `synth_repeats` (which writes the set for the
//! corpus, to be engraved and read back from PDF).

#![allow(dead_code)]

const WORDS: [&str; 5] = [
    "red kites rise over the long stone wall",
    "soft rain falls on the old mill road",
    "bright lamps glow by the quiet green lane",
    "cold wind sings in the tall dark pines",
    "white gulls wheel past the grey sea cliff",
];
const CHORUS: &str = "oh come and stay with me now";
const NAMED: [&str; 2] = ["(sing verse 1)", "(back to verse 1)"];
const KEYS: [i8; 5] = [0, 2, -1, -3, 1];

fn scale(key: i8) -> [&'static str; 5] {
    match key {
        0 => ["c", "d", "e", "g", "a"],
        2 => ["d", "e", "g", "a", "b"],
        -1 => ["c", "d", "f", "g", "a"],
        -3 => ["c", "d", "ef", "f", "g"],
        _ => ["d", "e", "fs", "g", "a"],
    }
}

fn chord(key: i8) -> (&'static str, &'static str) {
    match key {
        0 => ("<c4 e4 g4>", "c3"),
        2 => ("<d4 fs4 a4>", "d3"),
        -1 => ("<f4 a4 c5>", "f3"),
        -3 => ("<ef4 g4 bf4>", "ef3"),
        _ => ("<g4 b4 d5>", "g3"),
    }
}

/// A bar of the tune: `beats` quarters from step `k`, the first carrying its length.
fn tune(key: i8, beats: usize, k: usize) -> String {
    let p = scale(key);
    (0..beats)
        .map(|i| {
            let s = (k + i) % 5;
            let o = if s < 2 { 5 } else { 4 };
            format!("{}{o}{}", p[s], if i == 0 { "/4" } else { "" })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A song's shape.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub id: &'static str,
    pub title: &'static str,
    pub key: i8,
    pub beats: usize,
    pub verses: usize,
    /// The last ending's number: the first ending is numbered 1 to this less one.
    pub last: usize,
    /// `ds`, `dc` or none.
    pub jump: Option<&'static str>,
    /// Words naming the verse at the jump.
    pub named: Option<&'static str>,
}

/// What a song means: the times the repeat is taken where they are not the endings' numbers'
/// (`None` where those stand), the bar the jump returns to (0-based) and how often a
/// performance passes through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meant {
    pub times: Option<u32>,
    pub target: usize,
    pub passes: usize,
}

pub fn meant(s: &Shape) -> Meant {
    let target = if s.jump == Some("dc") { 0 } else { 2 };
    if s.jump.is_some() && s.named.is_none() && s.verses >= 3 && s.last >= s.verses {
        return Meant {
            times: Some(s.verses as u32 - 1),
            target,
            passes: s.verses,
        };
    }
    Meant {
        times: None,
        target,
        passes: s.last + usize::from(s.jump.is_some()),
    }
}

/// The endings' numbers: ("1,2", "3") for a last ending 3.
pub fn numbers(last: usize) -> (String, String) {
    let first: Vec<String> = (1..last).map(|i| i.to_string()).collect();
    (first.join(","), last.to_string())
}

/// The song's text, saying `times` at its repeat's end where given.
pub fn song(s: &Shape, times: Option<u32>) -> String {
    let whole = match s.beats {
        4 => "/1",
        3 => "/2.",
        _ => "/2",
    };
    let (ch, bass) = chord(s.key);
    let mut lines: Vec<String> = vec![
        format!("title: {}", s.title),
        String::new(),
        r#"part V "Voice" voice"#.into(),
        r#"part P "Piano" piano"#.into(),
        String::new(),
        format!("key {} major", s.key),
        format!("time {}/4", s.beats),
        "clef V treble".into(),
        "clef P.1 treble".into(),
        "clef P.2 bass".into(),
        String::new(),
    ];
    let mut n = 0;
    let mut bar = |head: &[String], voice: &str, lyrics: &[String], system: bool| {
        n += 1;
        lines.push(format!("bar {n}{}", if system { " system" } else { "" }));
        lines.extend(head.iter().cloned());
        lines.push(format!("V: {voice}"));
        for (v, l) in lyrics.iter().enumerate() {
            let k = if v == 0 {
                String::new()
            } else {
                (v + 1).to_string()
            };
            lines.push(format!("V lyrics{k}: {l}"));
        }
        lines.push(format!("P.1: {ch}{whole}"));
        lines.push(format!("P.2: {bass}{whole}"));
        lines.push(String::new());
    };
    let words: Vec<Vec<&str>> = WORDS.iter().map(|w| w.split(' ').collect()).collect();
    let chorus: Vec<&str> = CHORUS.split(' ').collect();
    // an intro, but not before a D.C.'s section, which is the piece's start
    let dc = s.jump == Some("dc");
    if !dc {
        bar(&[], "R", &[], true);
        bar(&[], "R", &[], false);
    }
    // the section: four bars of verses
    for k in 0..4 {
        let mut head = Vec::new();
        if k == 0 && !dc {
            head.push("barline repeat-start".to_string());
        }
        if k == 0 && s.jump == Some("ds") {
            head.push("jump segno".to_string());
        }
        if k == 3 && s.jump.is_some() {
            head.push("jump to-coda".to_string());
        }
        let ly: Vec<String> = (0..s.verses)
            .map(|v| {
                (0..s.beats)
                    .map(|j| words[v][(k * s.beats + j) % words[v].len()])
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        bar(&head, &tune(s.key, s.beats, k), &ly, k == 0 && dc);
    }
    // the chorus: one line of words
    for k in 0..2 {
        let ly = (0..s.beats)
            .map(|j| chorus[(k * s.beats + j) % chorus.len()])
            .collect::<Vec<_>>()
            .join(" ");
        bar(&[], &tune(s.key, s.beats, 4 + k), &[ly], false);
    }
    // the endings
    let (first, last) = numbers(s.last);
    let end = match times {
        Some(t) => format!("barline repeat-end times={t}"),
        None => "barline repeat-end".to_string(),
    };
    bar(
        &[format!("ending {first}"), end],
        &tune(s.key, s.beats, 1),
        &[],
        false,
    );
    let mut head = vec![format!("ending {last}")];
    match s.jump {
        Some(j) => head.push(format!("jump {j}-al-coda")),
        None => head.push("barline final".to_string()),
    }
    let held = match s.named {
        Some(w) => format!(r#"^"{w}" c5{whole}"#),
        None => format!("c5{whole}"),
    };
    bar(&head, &held, &[], false);
    if s.jump.is_some() {
        let coda = format!("e5/4 {}", ["d5", "c5", "c5"][..s.beats - 1].join(" "));
        let ly = chorus[..s.beats].join(" ");
        bar(&["jump coda".to_string()], &coda, &[ly], true);
        bar(
            &["barline final".to_string()],
            &format!("c5{whole}"),
            &[],
            false,
        );
    }
    lines.join("\n")
}

/// The generated category, ids `s001` on.
pub fn grid() -> Vec<Shape> {
    const TITLES: [&str; 10] = [
        "Kites",
        "Mill Road",
        "Green Lane",
        "Tall Pines",
        "Sea Cliff",
        "Stone Wall",
        "Old Bridge",
        "Hill Farm",
        "Low Meadow",
        "Far Shore",
    ];
    let mut shapes = Vec::new();
    for verses in 2..=5usize {
        for last in verses.saturating_sub(1).max(2)..=(verses + 1).min(5) {
            for jump in [None, Some("ds"), Some("dc")] {
                shapes.push((verses, last, jump, None));
                if jump.is_some() && verses >= 3 && last >= verses {
                    shapes.push((verses, last, jump, Some(NAMED[shapes.len() % 2])));
                }
            }
        }
    }
    shapes
        .into_iter()
        .enumerate()
        .map(|(i, (verses, last, jump, named))| Shape {
            id: Box::leak(format!("s{:03}", i + 1).into_boxed_str()),
            title: Box::leak(format!("{} {}", TITLES[i % TITLES.len()], i + 1).into_boxed_str()),
            key: KEYS[i % KEYS.len()],
            beats: [4, 3, 2][i % 3],
            verses,
            last,
            jump,
            named,
        })
        .collect()
}

/// A kept song's shape: id, title, key, beats, verses, last ending, jump, words at the jump.
type Row = (
    &'static str,
    &'static str,
    i8,
    usize,
    usize,
    usize,
    Option<&'static str>,
    Option<&'static str>,
);

const fn fixture(r: Row) -> Shape {
    let (id, title, key, beats, verses, last, jump, named) = r;
    Shape {
        id,
        title,
        key,
        beats,
        verses,
        last,
        jump,
        named,
    }
}

/// The seven songs of `tests/repeats/`, each kept with the times it means.
pub const FIXTURES: [Shape; 7] = [
    // the disagreement: the words' count is the answer
    fixture(("r01", "Kites Over the Wall", 0, 4, 3, 3, Some("ds"), None)),
    fixture(("r02", "The Mill Road", 2, 3, 3, 3, Some("dc"), None)),
    fixture(("r03", "Lamps in the Lane", -1, 4, 4, 4, Some("ds"), None)),
    // the page names the verse after the jump: the numbers stand
    fixture((
        "r04",
        "Pines in the Wind",
        0,
        3,
        3,
        3,
        Some("ds"),
        Some("(sing verse 1)"),
    )),
    // no disagreement
    fixture(("r05", "Three Times Round", 2, 4, 3, 3, None, None)),
    fixture(("r06", "Two Verses Home", -1, 4, 2, 2, Some("ds"), None)),
    fixture((
        "r07",
        "The Third After the Sign",
        0,
        4,
        3,
        2,
        Some("ds"),
        None,
    )),
];
