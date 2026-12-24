//! Throwaway probes of the CANAL survey: they print, and assert nothing.
//! Run one at a time: `cargo test -p step-import --test canal_survey <name> -- --nocapture`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    dead_code
)]
mod consumers;
mod proxy;
mod walls;
mod witness;
mod cost;
