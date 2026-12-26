---
id: the-embedding-doors-pair-budget-is-restated-in-the-sweep-and-topo-tests
kind: issue
title: The embedding doors' pair budget, 65,536, is restated in the sweep and topo test files, kept in step with editor_core's constant by prose
status: dispatched
opened: 2026-12-22
priority: P3
cost: E
branch: embedsmooth/quick-embedbudget
---

## Finding

From the review of PR 9814 (its style lane, Q1). `65_536` is written out as
the doors' pair budget in 25 files under `crates/sweep/tests/` and 4 under
`crates/topo/tests/`. Seven of the sweep files name it as a constant
(`BUDGET`, or `MAX_CELL_PAIRS` in
`a_thin_slabs_end_face_is_read_whole.rs`); the rest write the literal. The
values they mean to equal are
`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS` (which is
`drive::DEFAULT_MAX_LEAVES`) and `CAVITY_MAX_CELL_PAIRS` in
`crates/topo/src/shell.rs`, itself a literal beside a comment naming the
other. Only prose keeps them in step: a change to either door's budget
leaves the tests asking at the old one, green.

Neither crate's tests can name `editor_core`'s constant, since
`editor_core` depends on both. `topo::clearance` already holds the depth's
default (`DEFAULT_MAX_CELL_DEPTH`), which these tests do name.

**Done when** the pair budget has one home the doors and these tests read.
