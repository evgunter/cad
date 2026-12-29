//! Reviewer probes of PR 12176: `r12176 <probe> [args]`.
#![allow(
    missing_docs,
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod common;
mod log;
mod normal;
mod ops;
mod rest;
mod seam;
mod split;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    let rest = &args[1..];
    match args[0].as_str() {
        "normal" => normal::run(rest),
        "split" => split::run(rest),
        "rest" => rest::run(rest),
        "ops" => ops::run(rest),
        "seam" => seam::run(rest),
        "log" => log::run(rest),
        other => panic!("{other}"),
    }
}
