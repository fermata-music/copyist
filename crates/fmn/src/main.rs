//! `fmn SCORE.fmn [--out SCORE.musicxml] [--check]`: compiles a hand transcription to MusicXML,
//! or says in one line which bar it refuses and why. `fmn --version` names the release, which is
//! how a program that ships it (the scan-to-score skill) checks it has the one it pinned.
//!
//! What it prints is read by programs: the success line `OUT: N bars, N notes, N syllables` on
//! stdout, `warning: ...` and `error: ...` lines on stderr, exit 0 on success, 1 on a refusal or
//! an I/O error, 2 on a usage error. Changing any of these is a breaking change of the CLI.

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: fmn SCORE.fmn [--out SCORE.musicxml] [--check]";

fn main() -> ExitCode {
    let mut input = None;
    let mut out = None;
    let mut check = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--version" | "-V" => {
                println!("fmn {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--out" => match args.next() {
                Some(o) => out = Some(PathBuf::from(o)),
                None => {
                    eprintln!("{USAGE}");
                    return ExitCode::from(2);
                }
            },
            "--check" => check = true,
            // as Fermata's CLI is called, `fermata-cli transcribe SCORE.fmn`
            "transcribe" => {}
            _ if input.is_none() => input = Some(PathBuf::from(a)),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let Some(input) = input else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let text = match std::fs::read_to_string(&input) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: reading {}: {e}", input.display());
            return ExitCode::FAILURE;
        }
    };
    match fm_transcribe::compile(&text) {
        Ok(c) => {
            for w in &c.warnings {
                eprintln!("warning: {w}");
            }
            let out = out.unwrap_or_else(|| input.with_extension("musicxml"));
            if !check {
                if let Err(e) = std::fs::write(&out, &c.musicxml) {
                    eprintln!("error: writing {}: {e}", out.display());
                    return ExitCode::FAILURE;
                }
            }
            println!(
                "{}: {} bars, {} notes, {} syllables",
                out.display(),
                c.bars,
                c.notes,
                c.syllables
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: compiling {}: {e:#}", input.display());
            ExitCode::FAILURE
        }
    }
}
