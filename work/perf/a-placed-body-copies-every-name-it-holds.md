---
id: a-placed-body-copies-every-name-it-holds
kind: issue
title: placing a body copies every name that it holds
status: parked
opened: 2026-12-26
priority: P3
cost: E
blocked_on: [an-instance-marks-the-names-of-its-own-copy]
---


`wire_place` writes the whole name table twice for a body that it only
moves. Measured on `fb0b155c24e` with a plate of 99 holes that also has a
copy in the world, as shares of the step that adds one more hole:

- `name_copy` (`crates/editor-core/src/names/emit.rs`), 0.42%: it inserts
  `(**name).clone()` through `insert`, so each name is copied under a new
  handle, and the operand's and the copy's tables share none of them.
- `NameTable::project(0)`, 0.30%: it inserts again every row of a table
  that already has one body.

**The fix, not tried**: `name_copy` inserts the handle (`insert_ref`,
`insert_tied_ref`), and `project` returns the shared table where it would
change nothing. PR 11250 changes `name_copy`, so this follows it. Once
placements mark their names, a marked name is new and has to be made: see
then what is left.
