//! Empty: this crate exists for its `[dev-dependencies]` (see its
//! `Cargo.toml`), which fix the features a gate build resolves the
//! app-layer workspace members with.

// Every library root carries it (scripts/gates/conic-centre-reads.sh).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
