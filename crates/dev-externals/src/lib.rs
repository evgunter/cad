//! Empty: this crate exists for its `[dependencies]` (see its
//! `Cargo.toml`), which fix the features every test build resolves the
//! external crates with.

// Every library root carries it (scripts/gates/conic-centre-reads.sh).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
