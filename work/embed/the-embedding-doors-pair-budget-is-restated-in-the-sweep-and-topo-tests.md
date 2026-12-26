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

## Checked 2026-12-26: which home, and a third door

Not mechanical yet. The literal now stands in 41 files under
`crates/sweep/tests/` and 6 under `crates/topo/tests/`, and three
constants write it for a door: `drive::DEFAULT_MAX_LEAVES`,
`CAVITY_MAX_CELL_PAIRS`, and `PAIR_MAX_CELL_PAIRS` in
`crates/topo/src/draft.rs` (one pair of faces).
The home that every
reader can name is `topo::clearance`, beside `DEFAULT_MAX_CELL_DEPTH`.
`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS` is by its own doc the
drive's leaf budget "rather than a second copy of it", so a home in
`topo` has to say which of the two follows: `DEFAULT_MAX_LEAVES` reads
`topo`'s constant, or the leaf budget and the pair budget come apart.
It also has to say whether the draft door's per-pair budget is the same
number or its own. And the tests are of two kinds: those that ask as the
doors ask should read the home, and those that chose a budget for
themselves, or pin a refusal that prints `max_cell_pairs: 65536`
(`sheets_part_on_slanted_rims.rs`, `self_intersection_proves_injectivity.rs`),
have to be told apart one by one. `crates/topo/src/shell.rs` is in open
PR 10403, so its constant moves after that lands.
