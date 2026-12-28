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

## A second case: the clevis's ear (2026-12-26, DEMOS)

`ear_outline` (`demos/tour/src/clevis.rs`, PR 11496) is two straight sides
and a half-circle tangent to both, standing on a trace of the foot's top face.
Rust closes it with `ProgramTarget::StartArriving`. Python cannot, and the
seam cannot move to a corner either: the ear's only two corners are the
crossings with the trace, and `Chain.at` takes a point.

**Done when, also**: `TestClevis` draws the ear down to the foot in one
document, and the audit's `clevis` row becomes a YES. That PR also moves the
citations in the audit's row and in `TestClevis`'s docstring here, from
`work/pydoor/python-writes-no-formula-into-a-path-step.md`.
