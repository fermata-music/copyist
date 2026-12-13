//! Songs whose repeat's endings are numbered for more passes than the verses at the jump's
//! target ask, and songs where they agree (`tests/repeats/`, made by `make.py`: invented tunes
//! and words). Each file says the times a person would choose (`barline repeat-end times=N`),
//! or none where the endings' numbers are right. Read with those times taken out, the reader's
//! judgement must write the same back, and played, each verse at the jump's target must be
//! sung the times the song means.

use std::path::Path;

/// Each song: its file, the bar the jump returns to (0-based), and how often the song passes
/// through it as meant.
const SONGS: &[(&str, usize, usize)] = &[
    // three verses, "1, 2" then "3" and a D.S. al Coda: the words' count, a verse each pass
    ("r01", 2, 3),
    // the same with a D.C. al Coda, in 3/4
    ("r02", 0, 3),
    // four verses, "1, 2, 3" then "4" and a D.S.
    ("r03", 2, 4),
    // as r01, but the page says "(sing verse 1)" at the jump: the numbers stand
    ("r04", 2, 4),
    // "1, 2" then "3" and no jump
    ("r05", 2, 3),
    // two verses, "1" then "2" and a D.S.
    ("r06", 2, 3),
    // three verses, "1" then "2" and a D.S.: verse 3 after the sign
    ("r07", 2, 3),
];

fn without_times(text: &str) -> String {
    text.lines()
        .map(|l| match l.split_once(" times=") {
            Some((head, _)) if l.starts_with("barline") => head.to_string(),
            _ => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_repeats_times_are_judged_as_its_song_means() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/repeats");
    for &(name, target, passes) in SONGS {
        let meant = std::fs::read_to_string(dir.join(format!("{name}.fmn"))).unwrap();
        let meant = meant.replace("\r\n", "\n");
        let (judged, _) = fm_transcribe::settle_repeats_by_words(&without_times(&meant)).unwrap();
        assert_eq!(
            judged.trim_end(),
            meant.trim_end(),
            "{name}: the times judged are not the song's"
        );
        let (score, _) = fm_score::fmn::parse(&judged).unwrap();
        let order = fm_score::sound::playing_order(&score).unwrap();
        let through = order.iter().filter(|&&b| b == target).count();
        assert_eq!(through, passes, "{name}: {order:?}");
        assert_eq!(
            order.last(),
            Some(&(score.bars.len() - 1)),
            "{name}: {order:?}"
        );
    }
}
