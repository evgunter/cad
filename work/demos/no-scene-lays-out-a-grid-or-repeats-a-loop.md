---
id: no-scene-lays-out-a-grid-or-repeats-a-loop
kind: unit
title: No scene lays out a grid of features or repeats a loop inside one profile
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
branch: demos/grid
pr: 11516
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `pncad::pattern::grid` and `LoopProgram::Each` are used by no scene. A perforated plate is both: holes drawn in the profile, whose count is a parameter, or pegs and vents laid out as a grid (a vented lid, a pin-fin heatsink).

## Read 2026-12-26 (nothing run)

The two doors are different in kind. `LoopProgram::Each` (`crates/editor-core/src/program.rs`) draws one written loop once per value of one `index`, stays one profile and not a family, and refuses a block inside a block (`ProgramRefusal::NestedBlock`). So an `Each` cannot nest a second `Each` to make a two-way grid of holes.
`pattern::grid` (`crates/pncad/src/pattern.rs`) places copies of a body over two indices, `inner` declared after `outer`, and its row directions may be a parallelogram's. The vented lid or pin-fin heatsink with rows and columns is that door; a single row of drawn holes whose count is a parameter is the `Each` one.
Calls to copy `grid` from: `crates/viewer/tests/pattern_of_a_pattern.rs` and `crates/pncad/tests/all.rs`.

## Closed

2026-12-26. The stop `soapdish` (`demos/tour/src/soapdish.rs`) is one document: a draining soap dish whose slots are one loop repeated by `LoopProgram::Each` inside the plate's profile, and whose pegs are one body laid out by `pncad::pattern::grid`. `slots` counts the slots, and `slots + 1` the ribs that the pegs stand on. No existing scene had room: `projectbox`, which has vents and bosses, is built on the kernel and has no document, and the fins of `heatsink` are a row that another row of this slate tapers.

Filed from it:

- `work/pydoor/a-python-chain-cannot-close-on-a-smooth-seam.md`
- `work/repeat/a-grid-of-holes-in-one-profile-has-no-block-of-two-indices.md`
- evidence on `the-tours-pattern-scenes-write-their-yields-by-hand`, `document-scenes-thread-their-document-by-hand-beside-recording` and DOCTAIL's `a-unions-fold-of-a-family-grows-faster-than-its-members`.
