---
id: main-red-topos-props-holds-code-only-its-tests-read
kind: issue
title: Main red: topo's props.rs holds a field and a method that only its tests read, so clippy without test targets refuses it
status: open
opened: 2026-12-23
priority: P1
cost: E
---

`cargo clippy -p topo -- -D warnings` is red on main at `dbfc5f9a0b`:

> error: field `lever` is never read (`crates/topo/src/props.rs:1695`)
> error: method `ends` is never used (`crates/topo/src/props.rs:1708`)

`SignReading::ends` and the `lever` of `SignReading::Exact` are read by
the file's own tests alone. Clippy with `--all-targets` builds those
tests and passes, so the lint job is green. The `viewer app feature` job
lints the viewer without test targets, for `wasm32` too, and is red for
every PR that runs it.

Seen by PR 10088's lane, whose diff touches nothing in `topo`, in CI and
again in a clean checkout of main.
