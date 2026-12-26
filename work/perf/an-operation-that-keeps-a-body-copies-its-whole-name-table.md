---
id: an-operation-that-keeps-a-body-copies-its-whole-name-table
kind: issue
title: an operation that continues a body copies the body's whole name table
status: open
opened: 2026-12-24
priority: P1
---

**A cut, a fillet, a chamfer and a shell each write a new table that
holds a row for every entity of the body**, though most rows are the ones
that the operation read. Since names pass on
(`work/perf/a-cut-renames-every-face-it-keeps.md`) such a row is the
operand's own handle and entity, so nothing new is said by writing it
again. What is left is two map inserts for each entity that the operation
did not touch, and the walk of the body that finds them.

- Where: `name_boolean` (`crates/editor-core/src/names/emit_topo.rs`)
  names every face, edge and vertex of the result, and so do `name_blend`
  and `name_shell`. The table is two `BTreeMap`s
  (`NameTable::forward` and `reverse`, `names/table.rs`).
- **What would close it**: a table that is its operand's table and a
  delta: the rows that the operation removed, and those that it made. A
  reader asks the delta first. The chain of deltas has to be bounded, or a
  read of a long chain walks all of it.
- The keys are the obstacle. A cut does not promise that an entity it
  leaves alone keeps its arena key, and the delta is only small if it does.
  Whether `topo`'s booleans can promise it is the first thing to find out.
- The record of shortened edges is already written this way
  (`EdgeDescent`): an edge left whole has no entry.
