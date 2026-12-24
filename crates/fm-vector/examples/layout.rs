//! `layout SCORE.pdf`: the pages' drawing as JSON (fm_vector::layout_json).
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match fm_vector::layout_json(&std::fs::read(&a[1]).expect("reading the PDF")) {
        Ok(j) => println!("{j}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
