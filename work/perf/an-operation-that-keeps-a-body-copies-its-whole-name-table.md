---
id: an-operation-that-keeps-a-body-copies-its-whole-name-table
kind: issue
title: an operation that continues a body copies the body's whole name table
status: open
opened: 2026-12-24
priority: P4
cost: H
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

## Measured: it is small

Counted in instructions on `fb0b155c24e` (callgrind, one thread, `f64`,
assertions off), through `evaluate_kept`: the run that adds one more hole
to a plate drilled one hole at a time.

| holes before the cut | 24 | 99 | 199 |
|---|---:|---:|---:|
| the whole step | 396M | 1,520M | 3,059M |
| all of a cut's naming | 1.64% | 1.80% | 1.85% |
| of it, writing the two maps | 0.17% | 0.23% | 0.22% |

The two maps are 2.3% of what the step holds in memory at 99 holes. So
this is P4 for now: a delta that saves only the writes saves 0.2%.

- **Look again when the rest of a cut is local.** Naming becomes 10% of
  the step once a cut of the 99-hole plate costs about 270M.
- **The saving is then in not walking the body**: the naming passes would
  read the operation's record of what it changed.
- In this chain every row passed on kept its arena key, and each cut made
  13 new rows. It is one shape only, with no merge, join, glue or divided
  face. `OperandKeys::Direct` states that surviving entities of the first
  operand keep their keys.
