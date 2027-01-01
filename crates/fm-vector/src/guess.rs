//! A bar the reader is not sure of is given as its best guess, not left blank: a person who checks
//! it mends a note or two and does not write the bar. The guess is the likeliest of the readings
//! the reader can make of the bar (`options.rs`), or, where it can make none, the notes as seen, in
//! their order, made to last the bar. It is listed with the bars not read (`Unread::guessed`), so
//! that it is asked about, and nothing else is read by it: no tie or slur runs out of it.

use crate::frac::Q;
use crate::options::{self, Seen};
use crate::staff::{Ev, Rest, Trem};

/// The shortest a note is made, to have the bar hold all that were seen: a 32nd.
const LEAST: (i64, i64) = (1, 8);

/// The best guess at a staff's bar, each voice as long as the bar; None where no note was seen in
/// it, or none that can be written.
pub(crate) fn of(seen: &Seen, name: &str) -> Option<Vec<Vec<Ev>>> {
    if !seen.events.iter().any(|e| e.is_note()) {
        return None;
    }
    let fills = |vs: &[Vec<Ev>]| vs.iter().all(|v| total(v) == seen.len);
    let noted = |vs: &[Vec<Ev>]| vs.iter().flatten().any(|e| e.is_note());
    let likeliest = (options::of(seen, name, None).readings.into_iter())
        .find(|vs| !vs.is_empty() && fills(vs) && noted(vs) && vs.iter().all(|v| paired(v)));
    let mut vs = likeliest.or_else(|| {
        let drafted = crate::review::drafted(seen)?;
        let made = |plain: bool| -> Option<Vec<Vec<Ev>>> {
            let made: Vec<Vec<Ev>> = (drafted.iter().cloned())
                .map(|v| lasting(if plain { plainly(v) } else { v }, seen.len))
                .collect();
            (noted(&made) && options::lines_of(&made, name, seen).is_some()).then_some(made)
        };
        // (and where a length has no note of its own, each note as the plain one next under it)
        made(false).or_else(|| made(true))
    })?;
    for e in vs.iter_mut().flatten() {
        e.before.clear();
        e.after.clear();
        (e.slur_open, e.slur_close) = (0, 0);
        e.tied.clear();
        e.held.clear();
        e.held_in.clear();
        e.tie_close.clear();
        e.gliss = false;
    }
    Some(vs)
}

/// Whether each tremolo between two notes has both in this voice, one after the other.
fn paired(v: &[Ev]) -> bool {
    let first = |e: Option<&Ev>| matches!(e.and_then(|e| e.tremolo), Some(Trem::Start(_)));
    let second = |e: Option<&Ev>| e.and_then(|e| e.tremolo) == Some(Trem::Stop);
    (0..=v.len()).all(|k| first(k.checked_sub(1).and_then(|k| v.get(k))) == second(v.get(k)))
}

fn total(v: &[Ev]) -> Q {
    v.iter().map(|e| e.takes()).sum()
}

/// Each note as the longest undotted note no longer than it is written, in no tuplet.
fn plainly(mut v: Vec<Ev>) -> Vec<Ev> {
    for e in v.iter_mut().filter(|e| e.grace.is_none()) {
        unnumber(e);
        let mut plain = Q::int(8);
        while plain > e.dur && plain > Q::new(LEAST.0, LEAST.1) {
            plain = plain / Q::int(2);
        }
        e.dur = plain;
    }
    v
}

/// A note out of its tuplets, as long as it is written.
fn unnumber(e: &mut Ev) {
    for (n, m, _) in std::mem::take(&mut e.tuplets) {
        e.dur = e.dur * Q::new(i64::from(n), i64::from(m));
    }
}

/// A voice made to last `len`: blank time after one that is short; one that is long has its
/// longest notes halved, the last of them first, and then its last notes left out.
fn lasting(mut v: Vec<Ev>, len: Q) -> Vec<Ev> {
    if total(&v) == len && paired(&v) {
        return v;
    }
    let least = Q::new(LEAST.0, LEAST.1);
    for e in v.iter_mut() {
        // (each as long as it is written: a number that is no tuplet's, a figured bass's under a
        // beam, is what most often leaves a bar short)
        unnumber(e);
        e.tremolo = None;
        if e.grace.is_none() && e.dur.is_zero() {
            e.dur = Q::ONE;
        }
    }
    while total(&v) > len {
        let longest = (v.iter().enumerate())
            .filter(|(_, e)| e.grace.is_none() && e.dur > least)
            .max_by(|a, b| a.1.dur.cmp(&b.1.dur).then(a.0.cmp(&b.0)))
            .map(|(k, _)| k);
        match longest {
            Some(k) => v[k].dur = v[k].dur / Q::int(2),
            None => drop(v.pop()),
        }
    }
    let left = len - total(&v);
    if !left.is_zero() {
        let x = v.last().map_or(0.0, |e| e.x);
        let mut rest = Ev::spacer(left, x);
        rest.rest = Rest::Blank;
        v.push(rest);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(durs: &[Q]) -> Vec<Ev> {
        (durs.iter().enumerate())
            .map(|(k, d)| {
                let mut e = Ev::new(Vec::new(), None, Some(true));
                (e.dur, e.x) = (*d, 10.0 * k as f64);
                (e.places, e.place_of) = (vec![30], vec![30]);
                e
            })
            .collect()
    }

    #[test]
    fn a_voice_is_made_to_last_its_bar_with_every_note_kept() {
        let four = Q::int(4);
        // short: blank time after it
        let v = lasting(notes(&[Q::ONE, Q::ONE]), four);
        assert_eq!((v.len(), total(&v)), (3, four));
        assert_eq!(v[2].rest, Rest::Blank);
        // long: the longest halved, none left out
        let v = lasting(notes(&[Q::int(2), Q::ONE, Q::int(2)]), four);
        assert_eq!((v.len(), total(&v)), (3, four));
        assert_eq!(v[2].dur, Q::ONE);
        // a tremolo whose second note went to another voice is none
        let mut lone = notes(&[Q::int(2), Q::int(2)]);
        lone[0].tremolo = Some(Trem::Start(3));
        assert!(!paired(&lone));
        let v = lasting(lone.clone(), four);
        assert!(total(&v) == four && v.iter().all(|e| e.tremolo.is_none()));
        lone[1].tremolo = Some(Trem::Stop);
        assert!(paired(&lone));
        // one that lasts it is as it was
        let v = lasting(notes(&[Q::int(2), Q::int(2)]), four);
        assert_eq!(v.len(), 2);
    }
}
