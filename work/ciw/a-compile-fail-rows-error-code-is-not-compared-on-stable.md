---
id: a-compile-fail-rows-error-code-is-not-compared-on-stable
kind: issue
title: A compile_fail row's error code is not compared on stable: a swapped code stays green
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Found by both reviews of PR 9004 (`oneround/claim-types`): its five
`compile_fail,EXXXX` doc rows in `crates/geom-brep/src/claim.rs` were
checked only by compiling each snippet by hand. **One reviewer swapped a
row's code (E0451 to another) and the row stayed green**: rustdoc on the
stable toolchain (`rust-toolchain.toml`) compares a `compile_fail` block's
error code only on nightly, so a stable `cargo test --doc` passes a
block that fails to compile for any reason.

This is every coded `compile_fail` row in the tree. `S216` (closed
2026-11-22, "not worth its latency") weighed the same class; this is a
fresh instance in a unit whose acceptance named each row's code, for
whoever reopens it: a row that names a code asserts a reason the build
does not check.
