//! Empty: this crate exists for its `[dev-dependencies]` (see its
//! `Cargo.toml`), which fix the features a gate build resolves the
//! workspace members with.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
