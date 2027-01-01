//! Which parts a system shows when it shows fewer staves than the score has (a program leaves a
//! staff out of a system in which it only rests). The page says it in several ways, and each is
//! held against every choice of parts the staves could be (`layout::parts_shown`: the choices
//! their grouping by barlines and the names printed beside them leave):
//!
//! - the braces and brackets at the system's left. One drawn round two or more staves in the
//!   fullest system is drawn round those of them a short system shows, when it shows two or
//!   more: a system with no brace over its top staves does not show both sopranos a brace joins;
//! - the barlines, which run through the staves of a group as far as they are shown;
//! - the clef each staff opens with, which is the clef its part was last left in (a tenor's
//!   treble clef an octave down is not the soprano's, a cello's bass clef not the voice's);
//! - the words under a staff, which make it a voice's.
//!
//! Where one choice is left, the system is that. Where several are, the staves they agree on
//! are read, and the parts they differ on are left unread through the system: of two sopranos
//! set alike, one printed and one not, nothing on the page says which is printed.
//!
//! Voices the score names nowhere are another matter (a choir that sings in unison, then in
//! three parts, then in six, its staves with no names). There is no part to mistake one for:
//! which of them a staff is, is only its place in the system. Such staves are read, as the top
//! ones of the voices they may be, and a notice says so.

use std::collections::BTreeSet;

use crate::layout::{self, Kind, Part, System};
use crate::page::{Page, Staff};
use crate::smufl;

/// What stands upright at a system's left over two staves or more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Tall {
    /// A brace (the font's glyph, or drawn as a curve).
    Brace,
    /// A line left of the system's own: a bracket.
    Line,
}

/// A system's grouping as drawn: the braces and brackets at its left, each with the first and
/// last staff it runs over, and whether the barlines join each staff to the one under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Marks {
    pub tall: Vec<(Tall, usize, usize)>,
    pub joins: Vec<bool>,
}

/// The grouping drawn on a system.
pub(crate) fn marks(pg: &Page, staves: &[Staff]) -> Marks {
    let sp = staves[0].sp();
    let left = staves.iter().map(|s| s.left).fold(f64::MAX, f64::min);
    let (top, bottom) = (staves[0].top(), staves[staves.len() - 1].bottom());
    // the staves a mark from y0 down to y1 runs over, if it is this system's and they are two
    // or more
    let over = |y0: f64, y1: f64| -> Option<(usize, usize)> {
        if y0 < top - 2.0 * sp || y1 > bottom + 2.0 * sp {
            return None;
        }
        let within: Vec<usize> = (0..staves.len())
            .filter(|&i| {
                let mid = (staves[i].top() + staves[i].bottom()) / 2.0;
                y0 - sp <= mid && mid <= y1 + sp
            })
            .collect();
        (within.len() >= 2).then(|| (within[0], within[within.len() - 1]))
    };
    let beside = |x: f64| left - 8.0 * sp < x && x < left + 0.5 * sp;
    let mut tall: Vec<(Tall, usize, usize)> = Vec::new();
    // (a brace's glyph is set at its foot and is as tall as its size)
    for g in pg
        .glyphs
        .iter()
        .filter(|g| g.code == 0xE000 && beside(g.x0))
    {
        if let Some((a, b)) = over(g.y - g.size, g.y) {
            tall.push((Tall::Brace, a, b));
        }
    }
    for c in pg
        .curves
        .iter()
        .filter(|c| beside(c.x0) && c.x1 < left + 0.5 * sp)
    {
        if c.y1 - c.y0 > 6.0 * sp {
            if let Some((a, b)) = over(c.y0, c.y1) {
                tall.push((Tall::Brace, a, b));
            }
        }
    }
    for v in pg
        .vlines
        .iter()
        .filter(|v| beside(v.x) && v.x < left - 0.4 * sp)
    {
        if let Some((a, b)) = over(v.y0, v.y1) {
            tall.push((Tall::Line, a, b));
        }
    }
    tall.sort();
    tall.dedup();
    let joins = (1..staves.len())
        .map(|i| layout::joined(pg, &staves[i - 1], &staves[i], left + 3.0 * sp))
        .collect();
    Marks { tall, joins }
}

/// The clef each staff of a system opens with: the first clef on it.
pub(crate) fn opening_clefs(pg: &Page, staves: &[Staff]) -> Vec<Option<&'static str>> {
    staves
        .iter()
        .map(|st| {
            let sp = st.sp();
            pg.glyphs
                .iter()
                .filter(|g| {
                    smufl::clef(g.code).is_some()
                        && st.top() - sp <= g.y
                        && g.y <= st.bottom() + sp
                        && g.x0 < st.left + 8.0 * sp
                })
                .min_by(|a, b| a.x0.total_cmp(&b.x0))
                .and_then(|g| smufl::clef_on(g.code, (st.bottom() - g.y) / sp + 1.0))
        })
        .collect()
}

/// What a short system shows of itself.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    pub marks: Marks,
    pub clefs: Vec<Option<&'static str>>,
    /// Whether words stand under each staff, as a voice's do.
    pub sung: Vec<bool>,
    /// How high each staff's notes lie ([`heights`]).
    pub heights: Vec<Option<f64>>,
}

pub(crate) fn seen(pg: &Page, staves: &[Staff]) -> Seen {
    Seen {
        marks: marks(pg, staves),
        clefs: opening_clefs(pg, staves),
        heights: heights(pg, staves),
        sung: (0..staves.len())
            .map(|i| {
                let st = &staves[i];
                let words = crate::lyrics::band(pg, st, staves.get(i + 1), st.left, st.right);
                words
                    .iter()
                    .filter(|w| w.text.chars().any(char::is_alphabetic))
                    .count()
                    >= 4
            })
            .collect(),
    }
}

/// How high each staff's notes lie by its opening clef: the middle of their heads, in steps of
/// the scale over C0. None where it has no clef or no note.
fn heights(pg: &Page, staves: &[Staff]) -> Vec<Option<f64>> {
    (staves.iter().zip(opening_clefs(pg, staves)))
        .map(|(st, clef)| {
            let sp = st.sp();
            let middle = (st.top() + st.bottom()) / 2.0;
            let mut off: Vec<f64> = (pg.glyphs.iter())
                .filter(|g| smufl::head(g.code).is_some() && st.left < g.x0 && g.x0 < st.right)
                .filter(|g| st.top() - 3.0 * sp < g.y && g.y < st.bottom() + 3.0 * sp)
                .map(|g| (middle - g.y) / sp * 2.0)
                .collect();
            off.sort_by(f64::total_cmp);
            Some(f64::from(smufl::clef_bottom(clef?) + 4) + off.get(off.len() / 2)?)
        })
        .collect()
}

/// The parts a short system's staves are read as, and those of the score's parts that the page
/// does not tell apart there (`doubted`: their staves' bars are left unread in this system,
/// shown or not).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Told {
    pub parts: Vec<usize>,
    pub doubted: Vec<usize>,
    /// Whether voices with no names were taken by their place, from the top.
    pub by_place: bool,
}

/// The score's staff (counted from the top of the fullest system) under each of a short
/// system's staves, were its groups the parts `choice` names.
fn staves_of(choice: &[usize], parts: &[Part]) -> Vec<(usize, usize)> {
    let mut firsts = Vec::new();
    let mut n = 0;
    for p in parts {
        firsts.push(n);
        n += p.staff_names().len();
    }
    choice
        .iter()
        .flat_map(|&j| (0..parts[j].staff_names().len()).map(move |k| (j, k)))
        .map(|(j, k)| (j, firsts[j] + k))
        .collect()
}

/// The braces and brackets of the fullest system as a system showing only `shown` of its
/// staves has them: each round the staves it still holds, where they are two or more.
fn tall_left(full: &Marks, shown: &[usize]) -> Vec<(Tall, usize, usize)> {
    let mut out: Vec<(Tall, usize, usize)> = full
        .tall
        .iter()
        .filter_map(|&(kind, a, b)| {
            let held: Vec<usize> = (0..shown.len())
                .filter(|&p| a <= shown[p] && shown[p] <= b)
                .collect();
            (held.len() >= 2).then(|| (kind, held[0], held[held.len() - 1]))
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Whether the barlines join each shown staff to the next shown one: where they run through
/// every staff between the two in the fullest system.
fn joins_left(full: &Marks, shown: &[usize]) -> Vec<bool> {
    shown
        .windows(2)
        .map(|w| (w[0]..w[1]).all(|g| full.joins.get(g).copied().unwrap_or(false)))
        .collect()
}

/// A sign on the page, held against a choice of parts: whether it allows it.
type Sign<'a> = dyn Fn(&Vec<usize>) -> bool + 'a;

/// A staff's clef, and how high its notes lie ([`heights`]).
type Own = (Option<&'static str>, Option<f64>);

/// Of the `choices` of parts for a short system, the ones the page allows, and so what the
/// system is read as. `full`: the fullest system's grouping; `clef_before`: the clef a staff
/// (by name) was last left in, where it has been read; `prefer`: the choice to read by when
/// more than one is left; `nameless`: the parts that are voices the score names nowhere; `goes_on`: whether a tie or slur ran on into this system from a staff
/// (by name) at the end of the system before, so that its part has a note here and is shown. A
/// sign that leaves no choice at all is not counted (it was misread, or the program sets it
/// otherwise). `own`: what each of the score's staves is like where all are shown. None when there is no choice to begin with.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tell(
    choices: &[Vec<usize>],
    parts: &[Part],
    full: &Marks,
    seen: &Seen,
    clef_before: &dyn Fn(&str) -> Option<&'static str>,
    goes_on: &dyn Fn(&str) -> bool,
    prefer: Option<&Vec<usize>>,
    nameless: &[bool],
    own: &[Own],
) -> Option<Told> {
    let mut left: Vec<&Vec<usize>> = choices.iter().collect();
    let some_voice = parts.iter().any(|p| p.kind == Kind::Voice);
    let by_tall = |c: &Vec<usize>| {
        let shown: Vec<usize> = staves_of(c, parts).iter().map(|s| s.1).collect();
        tall_left(full, &shown) == seen.marks.tall
    };
    let by_joins = |c: &Vec<usize>| {
        let shown: Vec<usize> = staves_of(c, parts).iter().map(|s| s.1).collect();
        joins_left(full, &shown) == seen.marks.joins
    };
    let by_clefs = |c: &Vec<usize>| {
        let names = c.iter().flat_map(|&j| parts[j].staff_names());
        names
            .zip(&seen.clefs)
            .all(|(name, here)| match (clef_before(&name), here) {
                (Some(before), Some(here)) => before == *here,
                _ => true,
            })
    };
    let by_words = |c: &Vec<usize>| {
        let kinds = c.iter().flat_map(|&j| {
            let n = parts[j].staff_names().len();
            (0..n).map(move |_| &parts[j].kind)
        });
        !some_voice
            || kinds
                .zip(&seen.sung)
                .all(|(kind, sung)| !sung || *kind != Kind::Other)
    };
    let by_going_on = |c: &Vec<usize>| {
        (0..parts.len())
            .filter(|j| !c.contains(j))
            .all(|j| !parts[j].staff_names().iter().any(|n| goes_on(n)))
    };
    let signs: [&Sign; 5] = [&by_tall, &by_joins, &by_clefs, &by_words, &by_going_on];
    for sign in signs {
        let kept: Vec<&Vec<usize>> = left.iter().copied().filter(|c| sign(c)).collect();
        if !kept.is_empty() {
            left = kept;
        }
    }
    // (read as the likeliest: where only voices are in doubt, the ones whose own staves have
    // these clefs and lie about as high, and of those that do alike the top ones; else the one
    // preferred)
    let voices_only = left.iter().all(|c| {
        (c.iter().filter(|j| !left[0].contains(j)))
            .chain(left[0].iter().filter(|j| !c.contains(j)))
            .all(|&j| parts[j].kind == Kind::Voice)
    });
    let off = |c: &Vec<usize>| -> (usize, i64) {
        let shown = staves_of(c, parts);
        let other_clef = (shown.iter().zip(&seen.clefs))
            .filter(|(s, here)| {
                let own = own.get(s.1).and_then(|o| o.0);
                own.is_some() && here.is_some() && own != **here
            })
            .count();
        let apart = (shown.iter().zip(&seen.heights))
            .filter_map(|(s, here)| Some((own.get(s.1)?.1? - (*here)?).abs()))
            // (to a fifth or so: two voices on one staff lie between their own)
            .map(|d| (d / 5.0) as i64)
            .sum();
        (other_clef, apart)
    };
    let read = match prefer.filter(|p| left.contains(p)) {
        _ if left.len() > 1 && voices_only => left
            .iter()
            .copied()
            .min_by_key(|c| (off(c), (*c).clone()))?,
        Some(p) => p,
        None => left.iter().copied().max()?,
    };
    // the parts the choices left differ on, staff by staff
    let all: Vec<Vec<usize>> = left
        .iter()
        .map(|c| staves_of(c, parts).iter().map(|s| s.0).collect())
        .collect();
    let mut doubted: BTreeSet<usize> = BTreeSet::new();
    for i in 0..all[0].len() {
        if all.iter().any(|c| c[i] != all[0][i]) {
            doubted.extend(all.iter().map(|c| c[i]));
        }
    }
    // (voices with no names: the top ones of them, unless an instrument's staff would have words
    // under it: the staves are then not the parts they are taken for)
    let words_apart = left.iter().copied().min().is_some_and(|c| {
        // (the page's own foot may stand under the last staff)
        let inner = seen.sung.len().saturating_sub(1);
        (staves_of(c, parts).iter().zip(&seen.sung[..inner]))
            .all(|(s, sung)| !sung || parts[s.0].kind == Kind::Voice)
    });
    let unnamed = doubted.iter().all(|&j| nameless.get(j) == Some(&true));
    if !doubted.is_empty() && unnamed && words_apart {
        return Some(Told {
            parts: left.iter().copied().min()?.clone(),
            doubted: Vec::new(),
            by_place: true,
        });
    }
    Some(Told {
        parts: read.clone(),
        doubted: doubted.into_iter().collect(),
        by_place: false,
    })
}

/// What is known of the score before any system is read: the fullest system's grouping, and
/// each short system's choices of parts with what it shows.
pub(crate) struct Short {
    full: Marks,
    /// By staff of the score, as the systems that show every staff have it.
    own: Vec<Own>,
    /// By system: its choices and what it shows; None for a system that shows every staff.
    systems: Vec<Option<(Vec<Vec<usize>>, Seen)>>,
    /// By part: whether it is a voice the score names nowhere.
    nameless: Vec<bool>,
    /// By system: where it shows fewer voices than the system after it, which of that system's
    /// staves go on with its own ([`goes_on_in`]).
    next: Vec<Option<Vec<usize>>>,
    /// By system: whether it shows one alone of several voices with no names.
    pub(crate) lone: Vec<bool>,
    /// By system: how many staves its voices with no names share, where it prints fewer than
    /// they are (one that goes on in the system after as some of its staves has that one's).
    pub(crate) staves: Vec<usize>,
}

/// A staff's notes as a row of their heads, left to right.
fn heads_of(pg: &Page, st: &Staff) -> Vec<u32> {
    let sp = st.sp();
    let mut heads: Vec<&crate::page::Glyph> = (pg.glyphs.iter())
        .filter(|g| smufl::head(g.code).is_some() && st.left < g.x0 && g.x0 < st.right)
        .filter(|g| st.top() - 3.0 * sp < g.y && g.y < st.bottom() + 3.0 * sp)
        .collect();
    heads.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    heads.iter().map(|g| g.code).collect()
}

/// How alike two rows are: the longest row in both, of the longer one's length.
fn alike(a: &[u32], b: &[u32]) -> f64 {
    let mut row = vec![0usize; b.len() + 1];
    for x in a {
        let mut before = 0;
        for (j, y) in b.iter().enumerate() {
            let here = row[j + 1];
            row[j + 1] = if x == y { before + 1 } else { here.max(row[j]) };
            before = here;
        }
    }
    row[b.len()] as f64 / a.len().max(b.len()).max(1) as f64
}

/// Which staves of the system after go on with a system's own, in order, where their rhythm says
/// so plainly and it is not the top ones (two voices of three, the middle one resting: the lower
/// goes on in the third staff). By the rows of their heads.
fn goes_on_in(own: &[Vec<u32>], after: &[Vec<u32>]) -> Option<Vec<usize>> {
    let (m, k) = (own.len(), after.len());
    if m < 2 || m >= k || k > 8 || own.iter().any(Vec::is_empty) {
        return None;
    }
    let score = |c: &[usize]| -> f64 { c.iter().zip(own).map(|(&j, o)| alike(o, &after[j])).sum() };
    let choices = (0u32..1 << k)
        .filter(|bits| bits.count_ones() as usize == m)
        .map(|bits| (0..k).filter(|j| bits >> j & 1 == 1).collect::<Vec<_>>());
    let mut ranked: Vec<(f64, Vec<usize>)> = choices.map(|c| (score(&c), c)).collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let top: Vec<usize> = (0..m).collect();
    (ranked[0].0 > score(&top) + 0.5).then(|| ranked.swap_remove(0).1)
}

pub(crate) fn short(pages: &[Page], systems: &[System], parts: &[Part]) -> Short {
    let total: usize = parts.iter().map(|p| p.staff_names().len()).sum();
    let full = systems
        .iter()
        .max_by_key(|s| s.staves.len())
        .map(|s| marks(&pages[s.page], &s.staves))
        .unwrap_or_default();
    let whole: Vec<Seen> = (systems.iter())
        .filter(|s| s.staves.len() == total)
        .map(|s| seen(&pages[s.page], &s.staves))
        .collect();
    let own = (0..total)
        .map(|i| {
            let mut at: Vec<f64> = whole.iter().filter_map(|s| s.heights[i]).collect();
            at.sort_by(f64::total_cmp);
            let clef = whole.iter().find_map(|s| s.clefs[i]);
            (clef, at.get(at.len() / 2).copied())
        })
        .collect();
    let nameless = layout::nameless(pages, systems, parts);
    // (the voices with no names stand over the other parts, and those are always shown)
    let voices = nameless.iter().filter(|n| **n).count();
    let sung = |s: &System| match nameless.iter().take(voices).all(|n| *n) {
        true => s.staves.len().saturating_sub(total - voices),
        false => 0,
    };
    let rows = |s: &System| -> Vec<Vec<u32>> {
        (s.staves[..sung(s)].iter())
            .map(|st| heads_of(&pages[s.page], st))
            .collect()
    };
    let next: Vec<Option<Vec<usize>>> = (0..systems.len())
        .map(|i| goes_on_in(&rows(&systems[i]), &rows(systems.get(i + 1)?)))
        .collect();
    let staves = (0..systems.len())
        .map(|i| sung(&systems[if next[i].is_some() { i + 1 } else { i }]))
        .collect();
    let lone = (systems.iter())
        .map(|s| voices > 1 && sung(s) == 1)
        .collect();
    let systems = systems
        .iter()
        .enumerate()
        .map(|(si, s)| {
            (s.staves.len() < total).then(|| {
                let pg = &pages[s.page];
                (
                    layout::parts_shown(pg, &s.staves, parts, si > 0),
                    seen(pg, &s.staves),
                )
            })
        })
        .collect();
    Short {
        full,
        own,
        systems,
        nameless,
        next,
        lone,
        staves,
    }
}

impl Short {
    /// System `si` told: see [`tell`].
    pub(crate) fn tell(
        &self,
        si: usize,
        parts: &[Part],
        clef_before: &dyn Fn(&str) -> Option<&'static str>,
        goes_on: &dyn Fn(&str) -> bool,
        prefer: Option<&Vec<usize>>,
    ) -> Option<Told> {
        let (choices, seen) = self.systems.get(si)?.as_ref()?;
        let mut told = tell(
            choices,
            parts,
            &self.full,
            seen,
            clef_before,
            goes_on,
            prefer,
            &self.nameless,
            &self.own,
        )?;
        if let (true, Some(next)) = (told.by_place, &self.next[si]) {
            let others = told.parts.iter().filter(|&&j| !self.nameless[j]);
            let by_next: Vec<usize> = next.iter().chain(others).copied().collect();
            if choices.contains(&by_next) {
                (told.parts, told.by_place) = (by_next, false);
            }
        }
        Some(told)
    }
}

/// Bars' numbers, in order, as their runs: `5-50, 71-82`.
pub(crate) fn runs(bars: &[i64]) -> String {
    let mut out: Vec<(i64, i64)> = Vec::new();
    for &b in bars {
        match out.last_mut() {
            Some(r) if r.1 == b || r.1 + 1 == b => r.1 = b,
            _ => out.push((b, b)),
        }
    }
    let said = |&(a, b): &(i64, i64)| match a == b {
        true => a.to_string(),
        false => format!("{a}-{b}"),
    };
    out.iter().map(said).collect::<Vec<_>>().join(", ")
}

/// Why a doubted part's bars in a system are left unread: the parts it may be mistaken for.
pub(crate) fn why(staff: &str, doubted: &[usize], parts: &[Part]) -> String {
    let ids: Vec<&str> = doubted.iter().map(|&j| parts[j].id.as_str()).collect();
    format!(
        "{staff}: its system leaves staves out, and nothing on the page says which of {} it shows",
        ids.join(", ")
    )
}

/// Why a short system's bars are left unread when its staves fit none of the score's parts.
pub(crate) fn why_unfit(staff: &str) -> String {
    format!(
        "{staff}: its system leaves staves out, and its staves fit no choice of the score's parts"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(id: &str, kind: Kind) -> Part {
        Part {
            id: id.into(),
            name: id.into(),
            kind,
            printed: None,
        }
    }

    /// Two voices and a piano, the fullest system's staves joined only within the piano.
    fn two_voices() -> (Vec<Part>, Marks) {
        let parts = vec![
            part("V", Kind::Voice),
            part("V2", Kind::Voice),
            part("P", Kind::Piano),
        ];
        let full = Marks {
            tall: vec![(Tall::Brace, 2, 3)],
            joins: vec![false, false, true],
        };
        (parts, full)
    }

    fn seen_one_voice(sung: bool) -> Seen {
        Seen {
            marks: Marks {
                tall: vec![(Tall::Brace, 1, 2)],
                joins: vec![false, true],
            },
            clefs: vec![Some("treble"), Some("treble"), Some("bass")],
            sung: vec![sung, false, false],
            heights: Vec::new(),
        }
    }

    #[test]
    fn two_voices_set_alike_are_doubted() {
        let (parts, full) = two_voices();
        let choices = vec![vec![0, 2], vec![1, 2]];
        let none = |_: &str| None;
        let no = |_: &str| false;
        let told = tell(
            &choices,
            &parts,
            &full,
            &seen_one_voice(true),
            &none,
            &no,
            None,
            &[],
            &[],
        );
        assert_eq!(told.unwrap().doubted, [0, 1]);
    }

    #[test]
    fn of_voices_in_doubt_the_likeliest_has_the_staff_s_clef_and_height() {
        let (parts, full) = two_voices();
        let choices = vec![vec![0, 2], vec![1, 2]];
        let none = |_: &str| None;
        let no = |_: &str| false;
        let treble = Some("treble");
        let own = [
            (treble, Some(36.0)),
            (Some("bass"), Some(22.0)),
            (None, None),
            (None, None),
        ];
        let read = |clef: Option<&'static str>, height: f64| {
            let mut seen = seen_one_voice(true);
            seen.clefs[0] = clef;
            seen.heights = vec![Some(height), None, None];
            let told = tell(&choices, &parts, &full, &seen, &none, &no, None, &[], &own).unwrap();
            // (a guess all the same: both stay in doubt)
            assert_eq!(told.doubted, [0, 1]);
            told.parts
        };
        assert_eq!(read(treble, 35.0), [0, 2]);
        assert_eq!(read(Some("bass"), 35.0), [1, 2]);
        // no clef drawn: by its height, and where that says nothing the top one
        assert_eq!(read(None, 22.0), [1, 2]);
        assert_eq!(read(None, 29.0), [0, 2]);
    }

    #[test]
    fn a_tie_into_the_system_says_which_voice_it_shows() {
        let (parts, full) = two_voices();
        let choices = vec![vec![0, 2], vec![1, 2]];
        let none = |_: &str| None;
        let on = |n: &str| n == "V2";
        let told = tell(
            &choices,
            &parts,
            &full,
            &seen_one_voice(true),
            &none,
            &on,
            None,
            &[],
            &[],
        );
        assert_eq!(
            told,
            Some(Told {
                parts: vec![1, 2],
                doubted: vec![],
                by_place: false,
            })
        );
        // a tie from both: no choice keeps both, so it says nothing
        let both = |n: &str| n == "V" || n == "V2";
        let told = tell(
            &choices,
            &parts,
            &full,
            &seen_one_voice(true),
            &none,
            &both,
            None,
            &[],
            &[],
        );
        assert_eq!(told.unwrap().doubted, [0, 1]);
    }

    #[test]
    fn words_under_a_staff_make_it_the_voice_not_the_instrument() {
        let parts = vec![
            part("I", Kind::Other),
            part("V", Kind::Voice),
            part("P", Kind::Piano),
        ];
        let full = Marks {
            tall: vec![(Tall::Brace, 2, 3)],
            joins: vec![false, false, true],
        };
        let choices = vec![vec![0, 2], vec![1, 2]];
        let none = |_: &str| None;
        let no = |_: &str| false;
        // words under the piano's upper staff too (its marks): they do not count against it
        let mut seen = seen_one_voice(true);
        seen.sung[1] = true;
        let told = tell(&choices, &parts, &full, &seen, &none, &no, None, &[], &[]).unwrap();
        assert_eq!((told.parts, told.doubted), (vec![1, 2], vec![]));
        // no words: the instrument or the voice
        let told = tell(
            &choices,
            &parts,
            &full,
            &seen_one_voice(false),
            &none,
            &no,
            None,
            &[],
            &[],
        );
        assert_eq!(told.unwrap().doubted, [0, 1]);
    }

    #[test]
    fn a_tenor_s_clef_is_not_the_soprano_s() {
        let parts = vec![
            part("V", Kind::Voice),
            part("V2", Kind::Voice),
            part("P", Kind::Piano),
        ];
        let (_, full) = two_voices();
        let choices = vec![vec![0, 2], vec![1, 2]];
        let before = |n: &str| match n {
            "V" => Some("treble"),
            "V2" => Some("treble8"),
            _ => None,
        };
        let no = |_: &str| false;
        let mut seen = seen_one_voice(true);
        seen.clefs[0] = Some("treble8");
        let told = tell(&choices, &parts, &full, &seen, &before, &no, None, &[], &[]).unwrap();
        assert_eq!((told.parts, told.doubted), (vec![1, 2], vec![]));
    }

    #[test]
    fn a_brace_left_over_two_staves_shows_both_it_joins() {
        // two pianos, a brace round each; a system of one piano shows one brace either way, but
        // a system of a voice and a piano: barlines joined only within the piano
        let parts = vec![
            part("V", Kind::Voice),
            part("P", Kind::Piano),
            part("P2", Kind::Piano),
        ];
        let full = Marks {
            tall: vec![(Tall::Brace, 1, 2), (Tall::Brace, 3, 4)],
            joins: vec![false, true, false, true],
        };
        let seen = Seen {
            marks: Marks {
                tall: vec![(Tall::Brace, 0, 1), (Tall::Brace, 2, 3)],
                joins: vec![true, false, true],
            },
            clefs: vec![None; 4],
            sung: vec![false; 4],
            heights: Vec::new(),
        };
        let choices = vec![vec![1, 2]];
        let none = |_: &str| None;
        let no = |_: &str| false;
        let told = tell(&choices, &parts, &full, &seen, &none, &no, None, &[], &[]).unwrap();
        assert_eq!((told.parts, told.doubted), (vec![1, 2], vec![]));
    }

    #[test]
    fn bars_are_said_by_their_runs() {
        assert_eq!(runs(&[1, 2, 3, 7, 9, 10]), "1-3, 7, 9-10");
    }

    #[test]
    fn voices_with_no_names_are_read_from_the_top() {
        // one staff of two voices the score names nowhere, over its piano: the upper of them
        let (parts, full) = two_voices();
        let choices = vec![vec![0, 2], vec![1, 2]];
        let none = |_: &str| None;
        let seen = seen_one_voice(true);
        let told = |goes_on: &dyn Fn(&str) -> bool, nameless: &[bool]| {
            tell(
                &choices,
                &parts,
                &full,
                &seen,
                &none,
                goes_on,
                None,
                nameless,
                &[],
            )
            .unwrap()
        };
        let no = |_: &str| false;
        let got = told(&no, &[true, true, false]);
        assert_eq!((got.parts, got.doubted), (vec![0, 2], vec![]));
        assert!(got.by_place);
        // what the page says still counts: a tie runs on from the lower
        let on = |n: &str| n == "V2";
        let got = told(&on, &[true, true, false]);
        assert_eq!((got.parts, got.by_place), (vec![1, 2], false));
        // one of them named: which is shown is a doubt again
        assert_eq!(told(&no, &[false, true, false]).doubted, [0, 1]);
        // words under what would be the piano's staves: they are other parts than these
        let mut words_all = seen.clone();
        words_all.sung = vec![true; words_all.sung.len()];
        let got = tell(
            &choices,
            &parts,
            &full,
            &words_all,
            &none,
            &no,
            None,
            &[true, true, false],
            &[],
        )
        .unwrap();
        assert!(!got.by_place);
    }

    #[test]
    fn a_voice_resting_between_two_is_seen_by_the_system_after() {
        // whole, half and black heads
        let (w, h, b) = (0xE0A2, 0xE0A3, 0xE0A4);
        let long = vec![w, h, h];
        let moving = vec![h, b, b, b, b, h, b, b, b];
        let own = [long.clone(), moving.clone()];
        // the moving line goes on in the third staff, a voice coming in over it
        let after = [long.clone(), long.clone(), moving.clone()];
        assert_eq!(goes_on_in(&own, &after), Some(vec![0, 2]));
        // the top ones, and staves that tell nothing, are left to the usual choice
        assert_eq!(
            goes_on_in(&own, &[long.clone(), moving, long.clone()]),
            None
        );
        assert_eq!(goes_on_in(&own, &[long.clone(), long.clone(), long]), None);
    }
}
