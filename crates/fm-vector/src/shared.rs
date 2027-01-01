//! Voices that share a staff where a choir with no voices named is printed on fewer staves than
//! it has voices, but more than one.
//!
//! The page does not say there who sings which staff; another passage of the same score may. Where
//! every voice has its staff and they sing in fewer parts, the staves that are note for note the
//! same are the voices of one part: six staves that go two and two and two say how the six sing
//! from three. A system of one staff more than that divides the two voices whose staves are mostly
//! alike in it. Where the score shows no such passage, or shows two ways, nothing is shared out.

use std::collections::{BTreeMap, BTreeSet};

/// A short system's bars, and the number of sung staves its voices share (more than it prints
/// where one of them rests in it, unprinted).
pub(crate) type Short = (Vec<i64>, usize);

fn number(bar: &str) -> Option<i64> {
    (bar.strip_prefix("bar ")?.split_whitespace().next()?)
        .parse()
        .ok()
}

/// The text's head, and its bars.
fn split(text: &str) -> (&str, Vec<&str>) {
    let mut at: Vec<usize> = text.match_indices("\nbar ").map(|m| m.0 + 1).collect();
    let head = at.first().copied().unwrap_or(text.len());
    at.push(text.len());
    let bars = at.windows(2).map(|w| &text[w[0]..w[1]]).collect();
    (&text[..head], bars)
}

/// Whether a line is the staff's own (its notes, a second voice's, its words), and the rest of it.
fn of<'a>(line: &'a str, staff: &str) -> Option<&'a str> {
    (line.strip_prefix(staff)).filter(|r| r.starts_with([':', '/']) || r.starts_with(" lyrics"))
}

/// A staff's notes in a bar with no directions; None where it has no line or only rests.
fn sung(bar: &str, staff: &str) -> Option<String> {
    let lines: Vec<String> = (bar.lines())
        .filter_map(|l| of(l, staff))
        .filter(|r| !r.starts_with(" lyrics"))
        .map(crate::together::without_directions)
        .collect();
    let notes = lines.join("\n");
    let note = |t: &str| t.contains('/') && !t.starts_with(['r', 's', '/', ':']);
    notes.split([' ', '\n']).any(note).then_some(notes)
}

/// How many voices sing each of `staves` staves, from the top, as the score shows it.
fn sharing(bars: &[&str], voices: &[String], staves: usize, here: &[i64]) -> Option<Vec<usize>> {
    if staves < 2 || staves >= voices.len() {
        return None;
    }
    // how the voices go together where each has its staff
    let mut ways: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    for bar in bars {
        let all: Option<Vec<String>> = voices.iter().map(|v| sung(bar, v)).collect();
        let Some(all) = all else { continue };
        let mut way = vec![1];
        for w in all.windows(2) {
            match w[0] == w[1] {
                true => *way.last_mut()? += 1,
                false => way.push(1),
            }
        }
        *ways.entry(way).or_default() += 1;
    }
    let mut so: Vec<(usize, &Vec<usize>)> = (ways.iter())
        .filter(|(way, _)| way.len() == staves)
        .map(|(way, n)| (*n, way))
        .collect();
    so.sort_by(|a, b| b.cmp(a));
    if let Some(&(n, way)) = so.first() {
        let clear = n >= 3 && so.get(1).is_none_or(|o| n >= 2 * o.0);
        return clear.then(|| way.clone());
    }
    // one staff more than a way that is known: the two voices it divides
    let less = sharing(bars, voices, staves - 1, here)?;
    let mut same: Vec<(usize, usize)> = Vec::new();
    let mut both = 0;
    for s in 0..staves - 1 {
        let pairs: Vec<bool> = (bars.iter())
            .filter(|b| number(b).is_some_and(|n| here.contains(&n)))
            .filter_map(|b| Some(sung(b, &voices[s])? == sung(b, &voices[s + 1])?))
            .collect();
        both = both.max(pairs.len());
        same.push((pairs.iter().filter(|p| **p).count(), s));
    }
    same.sort_by(|a, b| b.cmp(a));
    let (n, s) = same[0];
    let clear = n >= 3 && 2 * n >= both && same.get(1).is_none_or(|o| n >= 2 * o.0);
    if !clear || less.get(s) != Some(&2) {
        return None;
    }
    let mut way = less;
    way.splice(s..=s, [1, 1]);
    Some(way)
}

/// The voices each staff is sung by: `1+2, 3+4, 5+6`.
fn said(way: &[usize]) -> String {
    let mut at = 0;
    let groups = way.iter().map(|n| {
        let of: Vec<String> = (at + 1..=at + n).map(|v| v.to_string()).collect();
        at += n;
        of.join("+")
    });
    groups.collect::<Vec<_>>().join(", ")
}

/// What was shared out: the score's text with each short system's staves written for all the
/// voices that sing them, each way with its bars for the notice, and by bar the staff each
/// voice sings from.
pub(crate) struct Shared {
    pub text: String,
    pub ways: Vec<(String, Vec<i64>)>,
    pub from: BTreeMap<i64, Vec<usize>>,
}

/// The `short` systems' staves, now the top voices' one each, shared out among `voices`. Systems
/// with a bar in `unread` are left as they are.
pub(crate) fn share(
    text: &str,
    voices: &[String],
    short: &[Short],
    unread: &BTreeSet<i64>,
) -> Shared {
    let (head, bars) = split(text);
    let clef = |v: &str| {
        let start = format!("clef {v} ");
        head.lines().find_map(|l| l.strip_prefix(start.as_str()))
    };
    let mut ways: Vec<(String, Vec<i64>)> = Vec::new();
    let mut from: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (own, staves) in short {
        let here: Vec<i64> = (short.iter().filter(|s| s.1 == *staves))
            .flat_map(|s| s.0.iter().copied())
            .collect();
        let Some(way) = sharing(&bars, voices, *staves, &here) else {
            continue;
        };
        let staff_of: Vec<usize> = (way.iter().enumerate())
            .flat_map(|(s, &n)| std::iter::repeat_n(s, n))
            .collect();
        // (a clef changed in it, or voices of two clefs on one staff, are more than a copy)
        let plain = (bars.iter())
            .filter(|b| number(b).is_some_and(|n| own.contains(&n)))
            .all(|b| {
                let changes = |v: &String| b.contains(&format!("\nclef {v} "));
                !voices.iter().any(changes)
            });
        let alike =
            (staff_of.iter().enumerate()).all(|(v, &s)| clef(&voices[v]) == clef(&voices[s]));
        if !plain || !alike || own.iter().any(|b| unread.contains(b)) {
            continue;
        }
        let way = said(&way);
        match ways.iter_mut().find(|w| w.0 == way) {
            Some(w) => w.1.extend(own),
            None => ways.push((way, own.clone())),
        }
        from.extend(own.iter().map(|&b| (b, staff_of.clone())));
    }
    let mut out = head.to_string();
    for bar in bars {
        match number(bar).and_then(|n| from.get(&n)) {
            Some(staff_of) => out.push_str(&shared_bar(bar, voices, staff_of)),
            None => out.push_str(bar),
        }
    }
    Shared {
        text: out,
        ways,
        from,
    }
}

/// A bar with each voice's lines those of the staff it sings from. A direction over the top staff
/// alone (a tempo's word, a cue) is the system's, and is written once.
fn shared_bar(bar: &str, voices: &[String], staff_of: &[usize]) -> String {
    let own = |l: &str| voices.iter().any(|v| of(l, v).is_some());
    let quoted = |l: &str| -> Vec<String> {
        l.split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect()
    };
    let lower: BTreeSet<String> = (bar.lines())
        .filter(|l| own(l) && of(l, &voices[0]).is_none())
        .flat_map(quoted)
        .collect();
    let mut lines: Vec<String> = Vec::new();
    for (v, &s) in staff_of.iter().enumerate() {
        let copy = v > 0 && staff_of[v - 1] == s;
        for rest in bar.lines().filter_map(|l| of(l, &voices[s])) {
            let once = copy && s == 0 && !rest.starts_with(" lyrics");
            let words = quoted(rest);
            let all = !words.is_empty() && words.iter().all(|q| lower.contains(q));
            let rest = match (rest.split_once(": "), once && !all) {
                (Some((label, body)), true) => {
                    format!("{label}: {}", crate::together::without_directions(body))
                }
                _ => rest.to_string(),
            };
            lines.push(format!("{}{rest}\n", voices[v]));
        }
    }
    let mut out = String::new();
    for l in bar.split_inclusive('\n') {
        if own(l) {
            out.extend(lines.drain(..));
        } else {
            out.push_str(l);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Six voices: four bars in pairs, two bars of three staves, and three of four, the top two
    /// mostly alike.
    fn score(pairs: usize) -> String {
        let head = (1..=6).map(|v| format!("part V{v} \"Voice\" voice\n"));
        let mut t: String = head.collect();
        t.push_str("\nkey 0 major\ntime 4/4\n\n");
        let mut bar = |n: usize, staves: &[&str]| {
            t.push_str(&format!("bar {n}\n"));
            for (k, s) in staves.iter().enumerate() {
                t.push_str(&format!("V{}: {s}\n", k + 1));
            }
            t.push('\n');
        };
        for n in 1..=4 {
            let low = if n <= pairs { "a4/1" } else { "g4/1" };
            bar(n, &["e5/1", "e5/1", "c5/1", "c5/1", "a4/1", low]);
        }
        bar(5, &["^\"both\"-- e5/2 d5/2", "c5/1", "^\"low\" a4/1"]);
        bar(6, &["e5/1 \\--", "c5/1", "a4/1"]);
        for n in 7..=9 {
            bar(n, &["e5/1", "e5/1", "c5/1", "a4/1"]);
        }
        t
    }

    fn read(text: &str) -> Shared {
        let voices: Vec<String> = (1..=6).map(|v| format!("V{v}")).collect();
        share(
            text,
            &voices,
            &[(vec![5, 6], 3), (vec![7, 8, 9], 4)],
            &BTreeSet::new(),
        )
    }

    #[test]
    fn voices_that_go_in_pairs_share_the_staves_of_a_short_system() {
        let got = read(&score(4));
        let ways = [
            ("1+2, 3+4, 5+6".to_string(), vec![5, 6]),
            ("1, 2, 3+4, 5+6".to_string(), vec![7, 8, 9]),
        ];
        assert_eq!(got.ways, ways);
        let want = "bar 5\nV1: ^\"both\"-- e5/2 d5/2\nV2: e5/2 d5/2\nV3: c5/1\nV4: c5/1\n\
                    V5: ^\"low\" a4/1\nV6: ^\"low\" a4/1\n";
        assert!(got.text.contains(want), "{}", got.text);
        assert!(fm_transcribe::compile(&got.text).is_ok());
    }

    #[test]
    fn with_no_plain_passage_in_pairs_nothing_is_shared() {
        let text = score(2);
        let got = read(&text);
        assert!(got.ways.is_empty());
        assert_eq!(got.text, text);
    }
}
