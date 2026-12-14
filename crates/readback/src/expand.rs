//! The order a score's bars are played in, from its repeats, endings and jumps. Taken from
//! Fermata's repeat expansion.
//!
//! - A backward repeat with no forward repeat before it goes back to the start, or to the bar
//!   after the last repeat section.
//! - An ending is chosen by the pass.
//! - After a D.C. or D.S., repeats are not taken again and the last ending of each bracket
//!   group is played, up to the coda: the coda is music not played before, and its repeats and
//!   endings are taken.
//! - "To Coda" and "Fine" apply only after a D.C. or D.S.

use crate::Bar;

struct EndingRange {
    start: usize,
    end: usize,
    last_in_group: bool,
}

fn ending_ranges(bars: &[Bar]) -> (Vec<EndingRange>, Vec<Option<usize>>) {
    let n = bars.len();
    let mut ranges: Vec<EndingRange> = Vec::new();
    let mut i = 0;
    while i < n {
        if bars[i].ending.is_some() {
            let start = i;
            let numbers = &bars[i].ending;
            while i + 1 < n && !bars[i].ending_last_bar && bars[i + 1].ending == *numbers {
                i += 1;
            }
            ranges.push(EndingRange {
                start,
                end: i,
                last_in_group: true,
            });
        }
        i += 1;
    }
    for k in 1..ranges.len() {
        if ranges[k].start == ranges[k - 1].end + 1 {
            ranges[k - 1].last_in_group = false;
        }
    }
    let mut range_of = vec![None; n];
    for (r, range) in ranges.iter().enumerate() {
        for slot in &mut range_of[range.start..=range.end] {
            *slot = Some(r);
        }
    }
    (ranges, range_of)
}

pub(crate) fn expand(bars: &[Bar]) -> Result<Vec<usize>, String> {
    let n = bars.len();
    let (ranges, range_of) = ending_ranges(bars);
    // the passes each bracket group's repeats take (none where no repeat closes one of it)
    let group_times: Vec<Option<u32>> = (0..ranges.len())
        .map(|r| {
            let mut first = r;
            while first > 0 && ranges[first].start == ranges[first - 1].end + 1 {
                first -= 1;
            }
            let mut last = r;
            while last + 1 < ranges.len() && ranges[last + 1].start == ranges[last].end + 1 {
                last += 1;
            }
            (ranges[first].start..=ranges[last].end)
                .filter_map(|k| bars[k].repeat_backward)
                .map(|t| t.max(2))
                .max()
        })
        .collect();
    let last_ending_now = |r: usize, pass: u32| {
        let mut last = r;
        while last + 1 < ranges.len() && ranges[last + 1].start == ranges[last].end + 1 {
            last += 1;
        }
        group_times[r].is_some_and(|t| pass >= t)
            && bars[ranges[last].start]
                .ending
                .as_ref()
                .is_some_and(|n| n.iter().all(|&k| k > pass))
    };
    let segno = bars.iter().position(|b| b.segno);
    let coda = bars.iter().position(|b| b.coda);
    let limit = n.saturating_mul(16).max(64);

    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    let mut section_start = 0usize;
    let mut pass = 1u32;
    let mut jumped = false;
    // repeats passed by after a D.C. or D.S. (not in the coda)
    let mut skip_repeats = false;

    while i < n {
        if out.len() > limit {
            return Err(format!(
                "the bars did not end (more than {limit} played): check the repeats and jumps"
            ));
        }
        let bar = &bars[i];

        if bar.repeat_forward && i != section_start {
            section_start = i;
            pass = 1;
        }

        if let (Some(r), Some(numbers)) = (range_of[i], bar.ending.as_ref()) {
            // after a D.C. or D.S. a bracket group plays its last ending, and so it does on
            // the last pass its repeats take where that ending's numbers are all still ahead
            // (it would be played on no pass): an ending "1, 2" whose repeat is taken once (the
            // words say so, `times="2"`) is left on the second pass for the "3" after it
            let play = if skip_repeats || last_ending_now(r, pass) {
                ranges[r].last_in_group
            } else {
                numbers.contains(&pass)
            };
            if !play {
                i = ranges[r].end + 1;
                continue;
            }
        }

        out.push(i);

        if jumped && bar.fine {
            break;
        }
        if jumped && bar.to_coda {
            if let Some(c) = coda.filter(|&c| c > i) {
                i = c;
                skip_repeats = false;
                section_start = c;
                pass = 1;
                continue;
            }
        }

        if let Some(times) = bar.repeat_backward {
            if !skip_repeats && pass < times.max(2) {
                pass += 1;
                i = section_start;
                continue;
            }
            pass = 1;
            section_start = i + 1;
        } else if let Some(r) = range_of[i] {
            // leaving a bracket group's last ending: the next backward repeat counts afresh
            if ranges[r].end == i && ranges[r].last_in_group {
                pass = 1;
                section_start = i + 1;
            }
        }

        if !jumped && bar.da_capo {
            jumped = true;
            skip_repeats = true;
            i = 0;
            section_start = 0;
            pass = 1;
            continue;
        }
        if !jumped && bar.dal_segno {
            let target = segno.ok_or(format!("D.S. in bar {i} but the score has no segno"))?;
            jumped = true;
            skip_repeats = true;
            i = target;
            section_start = target;
            pass = 1;
            continue;
        }

        i += 1;
    }

    Ok(out)
}
