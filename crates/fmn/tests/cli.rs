//! The CLI's contract with the programs that run it (the scan-to-score skill reads its output):
//! the success line on stdout, a refusal as one `error:` line and exit 1, a usage error exit 2.

use std::path::{Path, PathBuf};
use std::process::Command;

fn fmn() -> Command {
    Command::new(env!("CARGO_BIN_EXE_fmn"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fmn-cli");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

const FILLED: &str = "title: Two bars\npart P \"Piano\" piano\n\nkey 0 major\ntime 2/4\n\nbar 1\nP.1: c4/4 d4\nP.2: c3/2\n\nbar 2\nP.1: e4/2\nP.2: c3/2\n";

#[test]
fn compiles_and_says_what_it_wrote() {
    let src = scratch("filled.fmn");
    std::fs::write(&src, FILLED).unwrap();
    let out = scratch("filled.out.musicxml");
    let run = fmn().arg(&src).arg("--out").arg(&out).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let said = String::from_utf8(run.stdout).unwrap();
    assert!(
        said.trim_end().ends_with(": 2 bars, 5 notes, 0 syllables"),
        "{said}"
    );
    assert!(std::fs::read_to_string(&out)
        .unwrap()
        .contains("<score-partwise"));
}

#[test]
fn check_writes_nothing() {
    let src = scratch("checked.fmn");
    std::fs::write(&src, FILLED).unwrap();
    let out = scratch("checked.musicxml");
    let _ = std::fs::remove_file(&out);
    let run = fmn().arg(&src).arg("--check").output().unwrap();
    assert!(run.status.success());
    assert!(!out.exists());
}

#[test]
fn a_bar_its_voices_do_not_fill_is_refused() {
    let src = scratch("short.fmn");
    std::fs::write(&src, FILLED.replace("P.1: e4/2", "P.1: e4/4")).unwrap();
    let run = fmn().arg(&src).arg("--check").output().unwrap();
    assert_eq!(run.status.code(), Some(1));
    let said = String::from_utf8(run.stderr).unwrap();
    assert!(said.starts_with("error: compiling "), "{said}");
}

#[test]
fn usage_and_version() {
    assert_eq!(fmn().output().unwrap().status.code(), Some(2));
    let v = fmn().arg("--version").output().unwrap();
    assert!(v.status.success());
    assert_eq!(
        String::from_utf8(v.stdout).unwrap().trim(),
        format!("fmn {}", env!("CARGO_PKG_VERSION"))
    );
}
