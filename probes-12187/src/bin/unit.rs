//! REVIEW PROBE 12187: `shell.rs`'s own rows on the walls, one line each that is red.
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let all = topo::shell::rv_rows::all();
    let red: Vec<_> = all
        .iter()
        .filter(|(_, f)| std::panic::catch_unwind(f).is_err())
        .map(|(n, _)| *n)
        .collect();
    println!(
        "mutant {}: {} of {} red: {red:?}",
        std::env::var("RV_MUT").unwrap_or_default(),
        red.len(),
        all.len()
    );
}
