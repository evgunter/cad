---
id: a-python-chain-cannot-close-on-a-smooth-seam
kind: issue
title: Python's Chain cannot close smoothly: its targets leave out Start.arrives_tangent(), which its own refusal recommends
status: open
opened: 2026-12-26
priority: P2
cost: E
---


Found writing the `soapdish` stop, whose slots are closed by a tangent half-circle. In Rust the last piece of a `pncad::trace::Chain` runs to `ProgramTarget::StartArriving`, which says that the seam is smooth. Python's `Chain` takes a `TraceTarget`, `Start` or a point (`ChainTarget`, `crates/pncad-py/src/py/trace.rs`), so a loop with no corner cannot be drawn with it:

- closed at `Start`, the profile refuses at `evaluate`: "the SEAM's turn … is zero at tolerance and undeclared. Recourse: … declare it by ending the last step at Start, arriving tangent (`arrives_tangent`); otherwise cut the loop at a corner";
- `Start.arrives_tangent()`, which that sentence names and which the PATHS lattice takes, is a `TypeError` there.

A rounded slot has no corner to cut at. `Chain` is the only Python door whose steps take formulas (`python-writes-no-formula-into-a-path-step`), so a rounded slot that follows a parameter has no Python spelling. Run against the module built from `faff07abfb6`.

**The fix**: a `StartArriving` arm on `ChainTarget`, from the same `ArrivesTangentToken` that the lattice reads, with its line in `pncad.pyi` (`_ChainTarget`) and a test that closes a slot smoothly.
