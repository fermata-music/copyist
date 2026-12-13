//! The generated category of repeats (`synth/repeats.rs`): songs whose repeat's endings are
//! numbered for one more pass than the verses at the jump's target ask, and songs where they
//! agree, in every shape of the grid. For each song, as its page would be written (no times
//! said):
//!
//! - the reader's rule (`settle_repeats_by_words`) writes the times the song means, and nothing
//!   where the numbers stand;
//! - played, the jump's target is passed through as often as the song means, and the
//!   performance ends on the last bar;
//! - the settled text compiles, and its MusicXML read back (`fm_score`'s reader, and readback,
//!   which plays a MusicXML file as Fermata's player does) plays in the same order.
//!
//! The seven songs of `tests/repeats/` are the generator's too, kept with their times.

#[path = "synth/repeats.rs"]
mod repeats;

use repeats::{grid, meant, song, Shape, FIXTURES};

fn check(s: &Shape) {
    let m = meant(s);
    let page = song(s, None);
    let (settled, found) =
        fm_transcribe::settle_repeats_by_words(&page).unwrap_or_else(|e| panic!("{}: {e:#}", s.id));
    assert_eq!(
        settled.trim_end(),
        song(s, m.times).trim_end(),
        "{}: the times judged are not the song's ({s:?}, found {found:?})",
        s.id
    );
    let (score, _) = fm_score::fmn::parse(&settled).unwrap();
    let order = fm_score::sound::playing_order(&score).unwrap();
    let through = order.iter().filter(|&&b| b == m.target).count();
    assert_eq!(through, m.passes, "{}: {s:?} plays {order:?}", s.id);
    assert_eq!(
        order.last(),
        Some(&(score.bars.len() - 1)),
        "{}: {order:?}",
        s.id
    );

    let xml = fm_transcribe::compile(&settled)
        .unwrap_or_else(|e| panic!("{}: does not compile: {e:#}", s.id))
        .musicxml;
    let read = fm_score::musicxml::read::read(&xml).unwrap();
    assert_eq!(
        fm_score::sound::playing_order(&read).unwrap(),
        order,
        "{}: its MusicXML read back plays otherwise",
        s.id
    );
    let back = readback::parse_str(&xml).unwrap().playback_order().unwrap();
    assert_eq!(
        back, order,
        "{}: readback plays its MusicXML otherwise",
        s.id
    );
}

#[test]
fn every_generated_repeat_is_played_as_its_song_means() {
    let all = grid();
    assert_eq!(all.len(), 40);
    // the category holds both answers: the words' times and the numbers'
    assert_eq!(all.iter().filter(|s| meant(s).times.is_some()).count(), 10);
    for s in &all {
        check(s);
    }
}

#[test]
fn the_kept_songs_are_the_generators_and_are_played_as_they_mean() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/repeats");
    for s in &FIXTURES {
        let kept = std::fs::read_to_string(dir.join(format!("{}.fmn", s.id))).unwrap();
        assert_eq!(
            kept.replace("\r\n", "\n").trim_end(),
            song(s, meant(s).times).trim_end(),
            "{}: tests/repeats/{}.fmn is not the generator's song",
            s.id,
            s.id
        );
        check(s);
    }
}
