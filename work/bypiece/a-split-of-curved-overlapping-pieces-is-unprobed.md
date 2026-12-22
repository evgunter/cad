---
id: a-split-of-curved-overlapping-pieces-is-unprobed
kind: issue
title: A split of an assembly whose overlapping pieces are curved is unprobed: the per-piece nesting and sort were measured on planar pieces only
status: open
opened: 2026-12-22
priority: P3
cost: M
---

Filed by `bypiece/split-of-overlapping-assemble` (PR 9739), 2026-12-22.

## What

The split of an assembly whose pieces overlap acts on each piece: each
side's piece sort reads which operand solid each shell descends from
(`OperandSolids::descent`, `crates/topo/src/splitting/mod.rs`), and the
section nesting holds a hole or a slit only in an outline of its own
operand solid (`section_loops::may_hold`). Every fixture of it is
planar: the tee, the buried stub, the tube and rod, the pocket's floor
edge in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`.

No row splits overlapping curved pieces: a cylinder through a block, a
sphere half buried in a slab, two crossed cylinders. The nesting's
disjointness reads (`section_loops::outlines_disjoint`) and the sort's
witness probes take other arms on curved carriers.

## Owed

Probe those three through the document at f64 and Interval, and pin
what each does: two solids per side with each piece's volume, or a typed
refusal under the row that owns it.
