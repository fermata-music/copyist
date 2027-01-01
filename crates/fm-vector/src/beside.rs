//! Which note an articulation is of. A staff's band of the page ends halfway to the next staff,
//! and where staves or systems stand close, a chord on ledger lines has its accents and dots
//! past that line, in the other staff's band. The mark is the note's it stands by: the head over
//! or under it, or the end of a stem, whichever is nearest, on whatever staff.

use crate::page::{Glyph, Page, Staff};
use crate::smufl;

/// The heads a mark may be of, each with how far from the mark it is (or its stem's end).
fn near(pg: &Page, g: &Glyph, sp: f64) -> Vec<(f64, Glyph)> {
    let cx = (g.x0 + g.x1) / 2.0;
    let heads: Vec<&Glyph> = (pg.glyphs.iter())
        .filter(|h| smufl::head(h.code).is_some() && (h.y - g.y).abs() < 16.0 * sp)
        .filter(|h| h.x0 - 1.5 * sp < cx && cx < h.x1 + 1.5 * sp)
        .collect();
    let mut out: Vec<(f64, Glyph)> = (heads.iter())
        .filter(|h| ((h.x0 + h.x1) / 2.0 - cx).abs() < 0.9 * sp)
        .map(|h| ((h.y - g.y).abs(), **h))
        .collect();
    for v in pg.vlines.iter().filter(|v| (v.x - cx).abs() < 0.9 * sp) {
        // (past the stem's end, not along it)
        let past = (v.y0 - g.y).max(g.y - v.y1);
        if past < 0.0 || past > 3.5 * sp || v.y1 - v.y0 < 1.5 * sp {
            continue;
        }
        let on = |h: &&&Glyph| {
            let side = (h.x0 - v.x).abs().min((h.x1 - v.x).abs());
            side < 0.3 * sp && v.y0 - 0.5 * sp < h.y && h.y < v.y1 + 0.5 * sp
        };
        out.extend(heads.iter().find(on).map(|h| (past, **h)));
    }
    out
}

/// A system's articulations each given to the staff whose note it stands by, among the glyphs of
/// its staves; one that stands by a note of the system beside is taken out. Where two staves'
/// notes are about as near, it stays where it was.
pub(crate) fn settle(
    pg: &Page,
    staves: &[Staff],
    sides: (f64, f64),
    sp: f64,
    staff_glyphs: &mut [Vec<Glyph>],
) {
    let (top, bottom) = (staves[0].top(), staves[staves.len() - 1].bottom());
    let same = |a: &Glyph, b: &Glyph| a.code == b.code && a.x0 == b.x0 && a.y == b.y;
    let marks = pg.glyphs.iter().filter(|g| {
        smufl::articulation(g.code).is_some()
            && sides.0 <= g.x0
            && g.x0 <= sides.1
            && top - 16.0 * sp < g.y
            && g.y < bottom + 16.0 * sp
    });
    for g in marks {
        let staff_of = |h: &Glyph| {
            staff_glyphs
                .iter()
                .position(|s| s.iter().any(|o| same(o, h)))
        };
        let mut by: Vec<(f64, Option<usize>, Glyph)> = (near(pg, g, sp).into_iter())
            .map(|(d, h)| (d, staff_of(&h), h))
            .collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(&(d, staff, head)) = by.first() else {
            continue;
        };
        let rival = by.iter().find(|o| o.1 != staff);
        if d > 3.5 * sp || rival.is_some_and(|r| r.0 < d + 0.7 * sp) {
            continue;
        }
        // (a head within the system that no staff has was left out of it, and its mark is not
        // told by it)
        if staff.is_none() && top < head.y && head.y < bottom {
            continue;
        }
        for (j, glyphs) in staff_glyphs.iter_mut().enumerate() {
            let here = glyphs.iter().any(|o| same(o, g));
            if staff == Some(j) && !here {
                glyphs.push(*g);
            } else if staff != Some(j) && here {
                glyphs.retain(|o| !same(o, g));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::VLine;

    fn sign(code: u32, x0: f64, y: f64) -> Glyph {
        Glyph {
            code,
            x0,
            x1: x0 + 1.2,
            y,
            size: 4.0,
        }
    }

    #[test]
    fn an_accent_is_the_note_s_it_stands_by() {
        let staff = |top: f64| Staff {
            lines: [top, top + 1.0, top + 2.0, top + 3.0, top + 4.0],
            left: 0.0,
            right: 100.0,
            breaks: Vec::new(),
        };
        let staves = [staff(20.0), staff(36.0)];
        // a chord far under the upper staff with its accent in the lower's band, a note in the
        // lower; a note of the system below, its accent over it; an accent at a stem's end
        let (low, other) = (sign(0xE0A4, 10.0, 30.0), sign(0xE0A4, 30.0, 38.0));
        let (next, stemmed) = (sign(0xE0A4, 50.0, 50.0), sign(0xE0A4, 70.0, 37.0));
        let accents = [
            sign(0xE4A1, 10.0, 31.5),
            sign(0xE4A0, 50.0, 48.5),
            sign(0xE4A0, 70.5, 32.0),
        ];
        let pg = Page {
            glyphs: [&[low, other, next, stemmed][..], &accents[..]].concat(),
            vlines: vec![VLine {
                x: 71.2,
                y0: 33.5,
                y1: 37.0,
                w: 0.1,
            }],
            ..Page::default()
        };
        let mut of = vec![
            vec![low, accents[2]],
            vec![other, stemmed, accents[0], accents[1]],
        ];
        settle(&pg, &staves, (0.0, 100.0), 1.0, &mut of);
        let marks = |i: usize| -> Vec<f64> {
            (of[i]
                .iter()
                .filter(|g| smufl::articulation(g.code).is_some()))
            .map(|g| g.x0)
            .collect()
        };
        assert_eq!((marks(0), marks(1)), (vec![10.0], vec![70.5]));
        // between two staves' notes as near as each other it stays
        let mid = sign(0xE4A0, 10.0, 32.0);
        let pg = Page {
            glyphs: vec![low, sign(0xE0A4, 10.0, 34.2), mid],
            ..Page::default()
        };
        let mut of = vec![vec![low], vec![sign(0xE0A4, 10.0, 34.2), mid]];
        settle(&pg, &staves, (0.0, 100.0), 1.0, &mut of);
        assert_eq!((of[0].len(), of[1].len()), (1, 2));
    }
}
