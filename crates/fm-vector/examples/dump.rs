//! `cargo run -p fm-vector --example dump -- SCORE.pdf SYSTEM`: everything drawn over a system.
//! `... dump -- SCORE.pdf page N`: what page N holds before any staff is looked for.
//! `... dump -- SCORE.pdf fonts`: every font as the reader takes it, with each glyph's signature.

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&a[1]).expect("reading the PDF");
    if a[2] == "fonts" {
        print!("{}", fm_vector::dump_fonts(&bytes).unwrap_or_else(|e| e));
        return;
    }
    if a[2] == "page" {
        let n: usize = a[3].parse().expect("a page number");
        print!("{}", fm_vector::dump_page(&bytes, n).unwrap_or_else(|e| e));
        return;
    }
    let s: usize = a[2].parse().expect("a system number");
    print!(
        "{}",
        fm_vector::dump_system(&bytes, s).unwrap_or_else(|e| e)
    );
}
