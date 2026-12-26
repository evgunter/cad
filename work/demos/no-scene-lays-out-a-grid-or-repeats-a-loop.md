---
id: no-scene-lays-out-a-grid-or-repeats-a-loop
kind: unit
title: No scene lays out a grid of features or repeats a loop inside one profile
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `pncad::pattern::grid` and `LoopProgram::Each` are used by no scene. A perforated plate is both: holes drawn in the profile, whose count is a parameter, or pegs and vents laid out as a grid (a vented lid, a pin-fin heatsink).

## Read 2026-12-26 (nothing run)

The two doors are different in kind. `LoopProgram::Each` (`crates/editor-core/src/program.rs`) draws one written loop once per value of one `index`, stays one profile and not a family, and refuses a block inside a block (`ProgramRefusal::NestedBlock`). So an `Each` cannot nest a second `Each` to make a two-way grid of holes.
`pattern::grid` (`crates/pncad/src/pattern.rs`) places copies of a body over two indices, `inner` declared after `outer`, and its row directions may be a parallelogram's. The vented lid or pin-fin heatsink with rows and columns is that door; a single row of drawn holes whose count is a parameter is the `Each` one.
Calls to copy `grid` from: `crates/viewer/tests/pattern_of_a_pattern.rs` and `crates/pncad/tests/all.rs`.
