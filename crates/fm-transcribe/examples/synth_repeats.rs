//! The generated repeats category (`tests/synth/repeats.rs`) as a corpus set, to be engraved
//! (`tools/measure/measure.py engrave`) and read back from PDF:
//!
//! - `synth_repeats write OUT`: every song of the grid as its page would be written (no times
//!   said), OUT/src/ID.fmn and ID.musicxml, OUT/set.tsv (id, kind, file) and OUT/expect.tsv (the
//!   shape, the bar the jump returns to, the times meant or `-`, the passes through that bar).
//! - `synth_repeats score EXPECT.tsv DIR [--settle]`: score texts against what each song means.
//!
//! For every song of EXPECT.tsv, DIR/ID.fmn is the text: the generated source with `--settle`
//! (its `times=` taken out and judged again by `settle_repeats_by_words`, the reader's rule on
//! the text alone), else a reading of the song's PDF (`measure.py read`'s `out/`). Each is right
//! when its repeat says the times meant (`-`: none said) and a performance passes through the
//! jump's target as often as the song means. Prints a line a song that is not right and the
//! count; exits 1 when any is not.

#[path = "../tests/synth/repeats.rs"]
mod repeats;

use std::collections::HashMap;
use std::path::Path;

fn write(out: &Path) {
    let src = out.join("src");
    std::fs::create_dir_all(&src).expect("making OUT/src");
    let mut set = String::new();
    let mut expect = String::from("id\tverses\tendings\tjump\tnamed\ttarget\ttimes\tpasses\n");
    let all = repeats::grid();
    for s in &all {
        let m = repeats::meant(s);
        let text = repeats::song(s, None);
        let xml = fm_transcribe::compile(&text)
            .expect("a generated song compiles")
            .musicxml;
        std::fs::write(src.join(format!("{}.fmn", s.id)), &text).unwrap();
        std::fs::write(src.join(format!("{}.musicxml", s.id)), xml).unwrap();
        set += &format!("{}\tsynth\t{}.musicxml\n", s.id, s.id);
        let (first, last) = repeats::numbers(s.last);
        expect += &format!(
            "{}\t{}\t{first}/{last}\t{}\t{}\t{}\t{}\t{}\n",
            s.id,
            s.verses,
            s.jump.unwrap_or("-"),
            if s.named.is_some() { "yes" } else { "-" },
            m.target,
            m.times.map_or("-".into(), |t| t.to_string()),
            m.passes
        );
    }
    std::fs::write(out.join("set.tsv"), set).unwrap();
    std::fs::write(out.join("expect.tsv"), expect).unwrap();
    println!("written {}", all.len());
}

fn without_times(text: &str) -> String {
    text.lines()
        .map(|l| match l.split_once(" times=") {
            Some((head, _)) if l.starts_with("barline") => head.to_string(),
            _ => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn check(text: &str, settle: bool, target: usize) -> Result<(Option<u32>, usize), String> {
    let text = if settle {
        fm_transcribe::settle_repeats_by_words(&without_times(text))
            .map_err(|e| format!("not settled: {e:#}"))?
            .0
    } else {
        text.to_string()
    };
    let (score, _) = fm_score::fmn::parse(&text).map_err(|e| format!("does not parse: {e:#}"))?;
    let times = score.bars.iter().find_map(|b| b.repeat_times);
    let order = fm_score::sound::playing_order(&score).map_err(|e| format!("no order: {e:#}"))?;
    Ok((times, order.iter().filter(|&&b| b == target).count()))
}

fn main() {
    let mut a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("write") if a.len() == 3 => return write(Path::new(&a[2])),
        Some("score") if a.len() >= 4 => {
            a.remove(1);
        }
        _ => {
            eprintln!(
                "usage: synth_repeats write OUT | synth_repeats score EXPECT.tsv DIR [--settle]"
            );
            std::process::exit(2);
        }
    }
    let settle = a.iter().any(|x| x == "--settle");
    let expect = std::fs::read_to_string(&a[1]).expect("reading EXPECT.tsv");
    let (mut right, mut all) = (0, 0);
    for line in expect.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let row: HashMap<&str, &str> = [
            "id", "verses", "endings", "jump", "named", "target", "times", "passes",
        ]
        .into_iter()
        .zip(f.iter().copied())
        .collect();
        all += 1;
        let id = row["id"];
        let target: usize = row["target"].parse().unwrap();
        let meant_times = row["times"].parse::<u32>().ok();
        let meant_passes: usize = row["passes"].parse().unwrap();
        let path = Path::new(&a[2]).join(format!("{id}.fmn"));
        let got = match std::fs::read_to_string(&path) {
            Ok(t) => check(&t.replace("\r\n", "\n"), settle, target),
            Err(_) => Err("no reading".to_string()),
        };
        match got {
            Ok((t, p)) if t == meant_times && p == meant_passes => right += 1,
            Ok((t, p)) => println!(
                "{id}\t{} verses, endings {}, jump {}, named {}: times {} (meant {}), passes {p} (meant {meant_passes})",
                row["verses"],
                row["endings"],
                row["jump"],
                row["named"],
                t.map_or("-".into(), |t| t.to_string()),
                row["times"],
            ),
            Err(e) => println!("{id}\t{e}"),
        }
    }
    println!("synth repeats: {right} of {all} right");
    if right != all {
        std::process::exit(1);
    }
}
