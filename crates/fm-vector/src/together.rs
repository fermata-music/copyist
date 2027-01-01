//! Voices that sing together from one printed staff.
//!
//! A choir with no voices named that sings in unison is printed on one staff and its other
//! staves are left out. That staff is every voice's, not the first one's alone, where the page
//! says so: a name beside it ("Unison", "All", "Tutti"), or a direction over it that the choir
//! divides only from there ("3-part split", "divisi"). Its notes and words are then written for
//! each voice. Where the page prints fewer staves than voices and says nothing, nothing is added.

use crate::layout::System;
use crate::page::Page;
use crate::words::words_of;

/// Whether a name beside a staff, or a word over it, says all sing it.
fn says_all(text: &str) -> bool {
    let t = (text.trim_matches(|c: char| !c.is_alphabetic())).to_lowercase();
    matches!(
        t.as_str(),
        "unison" | "unis" | "all" | "tutti" | "unison choir"
    )
}

/// Whether a direction says the choir divides from there on.
fn says_divide(text: &str) -> bool {
    let t = text.to_lowercase();
    let words: Vec<&str> = (t.split(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .collect();
    let parts = (words.windows(2)).any(|w| w[0].parse::<u32>().is_ok() && w[1].starts_with("part"));
    (parts && words.contains(&"split")) || matches!(words[..], ["divisi"] | ["div"])
}

/// What a system with one sung staff says of it: that all sing it, that the choir divides in it.
fn said(pg: &Page, sys: &System) -> (bool, bool) {
    let st = &sys.staves[0];
    let sp = st.sp();
    let words = words_of(pg);
    let beside: Vec<&str> = (words.iter())
        .filter(|w| w.x1 < st.left - 0.5 * sp && st.top() - sp <= w.base)
        .filter(|w| w.base <= st.bottom() + 2.0 * sp)
        .map(|w| w.text.as_str())
        .collect();
    let over: Vec<&crate::words::Word> = (words.iter())
        .filter(|w| st.left <= w.x0 && st.top() - 8.0 * sp < w.base && w.base < st.top())
        .collect();
    let all = says_all(&beside.join(" "))
        || (over.iter()).any(|w| says_all(&w.text) && !w.text.eq_ignore_ascii_case("all"));
    let lines = crate::words::lines_of(&over.into_iter().cloned().collect::<Vec<_>>(), 0.3 * sp);
    (all, lines.iter().any(|l| says_divide(&l.text)))
}

/// By system: whether its one sung staff is all the voices'. `lone`: whether the system shows
/// one alone of several voices with no names. What one says holds for the systems of one sung
/// staff on end with it: after a name that all sing, before a direction that they divide.
pub(crate) fn unisons(pages: &[Page], systems: &[System], lone: &[bool]) -> Vec<bool> {
    let says: Vec<(bool, bool)> = (systems.iter().zip(lone))
        .map(|(s, lone)| match lone {
            true => said(&pages[s.page], s),
            false => (false, false),
        })
        .collect();
    held(lone, &says)
}

fn held(lone: &[bool], says: &[(bool, bool)]) -> Vec<bool> {
    let mut out = vec![false; lone.len()];
    let mut i = 0;
    while i < lone.len() {
        let end = (i..lone.len()).find(|&k| !lone[k]).unwrap_or(lone.len());
        let from = match (i..end).any(|k| says[k].1) {
            true => Some(i),
            false => (i..end).find(|&k| says[k].0),
        };
        for o in &mut out[from.unwrap_or(end)..end] {
            *o = true;
        }
        i = end.max(i + 1);
    }
    out
}

/// A voice's line without what is said once for all: words over the staff with their dashes,
/// rehearsal marks, tempos and chord symbols.
pub(crate) fn without_directions(line: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut rest = line.trim_start();
    while !rest.is_empty() {
        let quote = rest.find('"').filter(|&q| !rest[..q].contains(' '));
        let end = match quote.and_then(|q| rest[q + 1..].find('"').map(|e| q + e + 2)) {
            Some(close) => close + rest[close..].find(' ').unwrap_or(rest.len() - close),
            None => rest.find(' ').unwrap_or(rest.len()),
        };
        let (token, after) = rest.split_at(end);
        let once = quote.is_some()
            || token == "\\--"
            || ["\\mark:", "\\tempo:", "\\chord:"]
                .iter()
                .any(|m| token.starts_with(m));
        if !once {
            out.push(token);
        }
        rest = after.trim_start();
    }
    out.join(" ")
}

/// A staff first printed in a later system opens the score in the clef it has there: its first
/// `clef` line, where nothing of it is written before, goes to the head with the others'.
pub(crate) fn opening_clefs(text: &str) -> String {
    let Some(head) = text.find("\nbar ").map(|k| k + 1) else {
        return text.to_string();
    };
    let (mut head, body) = (text[..head].to_string(), &text[head..]);
    let mut met: Vec<&str> = Vec::new();
    let mut rest = String::new();
    for l in body.lines() {
        let clef = l.strip_prefix("clef ").and_then(|c| c.split_once(' '));
        let staff = clef.map_or_else(
            || l.split([':', ' ', '/']).next().unwrap_or(""),
            |(staff, _)| staff,
        );
        let first = !met.contains(&staff);
        met.push(staff);
        if clef.is_some() && first && !head.contains(&format!("\nclef {staff} ")) {
            let at = head.trim_end().len();
            head.insert_str(at, &format!("\n{l}"));
        } else {
            rest.push_str(l);
            rest.push('\n');
        }
    }
    head + &rest
}

/// A voice's line, and its words, up to where the direction over it says the choir divides: the
/// plain notes after it are rests, and their syllables go. None where nothing divides there, or
/// what follows is more than plain notes.
fn before_dividing(line: &str, words: &str) -> Option<(String, String)> {
    let at = line.match_indices('"').find_map(|(a, _)| {
        let end = a + 1 + line[a + 1..].find('"')?;
        says_divide(&line[a + 1..end]).then_some(end + 1)
    })?;
    let plain = |t: &str| {
        let (pitch, len) = t.split_once('/')?;
        let mut of = pitch.chars();
        (of.next().is_some_and(|c| ('a'..='g').contains(&c))
            && of.all(|c| c.is_ascii_digit() || "sf!".contains(c))
            && len.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .then(|| format!("r/{len}"))
    };
    let after: Vec<String> = (line[at..].split_whitespace())
        .map(plain)
        .collect::<Option<_>>()?;
    let before = without_directions(&line[..at]);
    let sung: Vec<&str> = words.split_whitespace().collect();
    let kept = sung.len().checked_sub(after.len())?;
    if before.ends_with('~') || after.is_empty() {
        return None;
    }
    Some((
        format!("{before} {}", after.join(" ")).trim().to_string(),
        sung[..kept].join(" "),
    ))
}

/// The score's text with voice `from`'s notes and words in `bars` written for each voice of `to`
/// too. A bar where one of those has a line already, or `from` has no note, is left. Where the
/// choir divides at the end of a bar, a voice the next bar does not show is out from there.
pub(crate) fn write(text: &str, bars: &[i64], from: &str, to: &[String]) -> String {
    let of = |line: &str, id: &str| -> bool {
        line.strip_prefix(id)
            .is_some_and(|r| r.starts_with([':', '/']) || r.starts_with(" lyrics"))
    };
    let mut out = String::new();
    let mut bar: Vec<&str> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let flush = |bar: &mut Vec<&str>, out: &mut String, next: &[&str]| {
        let number = (bar.first())
            .and_then(|l| l.strip_prefix("bar "))
            .and_then(|l| l.split_whitespace().next()?.parse::<i64>().ok());
        let mine: Vec<&str> = bar.iter().copied().filter(|l| of(l, from)).collect();
        let notes = |l: &&str| {
            let body = l.split_once(": ").map_or("", |b| b.1);
            !l.contains(" lyrics")
                && without_directions(body).split(' ').any(|t| {
                    t.contains('/')
                        && t.trim_start_matches('<')
                            .starts_with(|c: char| ('a'..='g').contains(&c))
                })
        };
        let wanted = number.is_some_and(|n| bars.contains(&n))
            && mine.iter().any(notes)
            && !bar.iter().any(|l| to.iter().any(|t| of(l, t)));
        let last = bar.iter().rposition(|l| of(l, from));
        for (k, l) in bar.iter().enumerate() {
            out.push_str(l);
            out.push('\n');
            if !wanted || Some(k) != last {
                continue;
            }
            for voice in to {
                let bar_after = next.iter().skip(1).take_while(|l| !l.starts_with("bar "));
                let goes_on = { bar_after }.any(|l| of(l, voice));
                if let (false, [notes, words]) = (goes_on || next.is_empty(), &mine[..]) {
                    let body = |l: &str| l.split_once(": ").map_or(String::new(), |b| b.1.into());
                    let whole = notes.starts_with(&format!("{from}: "))
                        && words.starts_with(&format!("{from} lyrics: "));
                    let cut = before_dividing(&body(notes), &body(words)).filter(|_| whole);
                    if let Some((notes, words)) = cut {
                        out.push_str(&format!("{voice}: {notes}\n"));
                        if !words.is_empty() {
                            out.push_str(&format!("{voice} lyrics: {words}\n"));
                        }
                        continue;
                    }
                }
                for l in &mine {
                    let (label, body) = l.split_once(": ").unwrap_or((l, ""));
                    let body = match label.contains(" lyrics") {
                        true => body.to_string(),
                        false => without_directions(body),
                    };
                    out.push_str(&format!("{voice}{}: {body}\n", &label[from.len()..]));
                }
            }
        }
        bar.clear();
    };
    for (k, &l) in lines.iter().enumerate() {
        if l.starts_with("bar ") {
            flush(&mut bar, &mut out, &lines[k..]);
        }
        bar.push(l);
    }
    flush(&mut bar, &mut out, &[]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_that_say_who_sings() {
        assert!(says_all("UNISON") && says_all("Unis.") && !says_all("Piano"));
        assert!(says_divide("3-part split") && says_divide("Divisi") && says_divide("div."));
        assert!(!says_divide("part of me") && !says_divide("3 times") && !says_divide("divine"));
    }

    #[test]
    fn a_unison_holds_up_to_where_the_choir_divides() {
        let (lone, other) = (true, false);
        let none = (false, false);
        // named at the first system and holding on; divided in the last of two; nothing said
        let lone = [lone, lone, other, lone, lone, other, lone];
        let says = [(true, false), none, none, none, (false, true), none, none];
        assert_eq!(
            held(&lone, &says),
            [true, true, false, true, true, false, false]
        );
    }

    #[test]
    fn a_staff_printed_later_opens_in_its_clef() {
        let text = "clef V treble\n\nbar 1\nV: c5/1\n\nbar 2\nclef V2 bass\nclef V alto\n\
                    V: c4/1\nV2: c3/1\n\nbar 3\nclef V2 treble\nV2: c5/1\n";
        let want = "clef V treble\nclef V2 bass\n\nbar 1\nV: c5/1\n\nbar 2\nclef V alto\n\
                    V: c4/1\nV2: c3/1\n\nbar 3\nclef V2 treble\nV2: c5/1\n";
        assert_eq!(opening_clefs(text), want);
    }

    #[test]
    fn a_voice_not_shown_after_the_choir_divides_is_out_from_there() {
        let text = "bar 1\nV: c5/2 d5/4 ^\"2-part split\" e5/4\nV lyrics: la la lu-\n\n\
                    bar 2\nV: e5/1\nV lyrics: na\nV2: c5/1\nV2 lyrics: na\n";
        let got = write(text, &[1], "V", &["V2".to_string(), "V3".to_string()]);
        assert!(
            got.contains("V2: c5/2 d5/4 e5/4\nV2 lyrics: la la lu-\n"),
            "{got}"
        );
        assert!(
            got.contains("V3: c5/2 d5/4 r/4\nV3 lyrics: la la\n"),
            "{got}"
        );
    }

    #[test]
    fn a_unison_is_written_for_every_voice() {
        let head = "part V \"Voice\" voice\npart V2 \"Voice\" voice\n\nkey 0 major\ntime 4/4\n\n";
        let text = format!(
            "{head}bar 1\nV: r/1\n\nbar 2\nV: ^\"both of us\" \\mf c5/2 d5/2\nV lyrics: la la\n\n\
             bar 3\nV: e5/1\nV2: c5/1\n"
        );
        let got = write(&text, &[1, 2, 3], "V", &["V2".to_string()]);
        assert!(
            got.contains("V2: \\mf c5/2 d5/2\nV2 lyrics: la la\n"),
            "{got}"
        );
        // a bar of rest, and one where the voice has its own line, are as they were
        assert_eq!(got.matches("V2:").count(), 2);
        assert!(fm_transcribe::compile(&got).is_ok());
    }
}
