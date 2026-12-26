---
id: names-left-loose-by-the-overlap-door-and-the-lost-regions
kind: issue
title: Four small things of style left by the overlap door and the lost regions: keys of two bodies in one row, names for one answer of four, a flag a line ignores, several ways to state a borders fixture
status: open
opened: 2026-12-25
priority: P4
cost: E
---


From the review of PR 10872. None changes an answer.

- `LostStretch` (`crates/topo/src/boolean/discard.rs`) holds keys of two bodies:
  `edge` is a key of the body the region stands in, and `ends` are the result's.
  Only the doc says so.
- `OverlapRefusal`, `OverlapRead` and the words "the overlap door"
  (`crates/topo/src/boolean/overlap.rs`) are named for one of the four answers
  that `region_meeting` gives.
- `CarrierRegion::new(body, cell, turned)` takes a flag that means nothing for a
  line.
- `crates/editor-core/tests/emit_union_borders.rs` states a fixture in several ways
  (`check`, `right_in_every_order`, `assert_right`), each with its own idea of what
  a right table has to hold.

Three faults that its review planted in the borders have no row:

- `lift` (`crates/topo/src/boolean/nary.rs`) asking a lost line for *Area* where it
  asks for *Points*, and a closed edge or stretch read as not beside its region
  (`runs_beside`, `crates/editor-core/src/names/borders.rs`). No body is known that
  shows either.
- In `plane_walls`, a touch left open that is dropped before `Answers::touch` takes
  it. The row for open answers starts at `Answers`, so it does not see that.
