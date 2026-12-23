---
id: a-path-sweeps-leg-names-are-positional
kind: issue
title: a path sweep's leg names are positional: adding or removing a path leg renames every entity after it
status: open
opened: 2026-12-06
priority: P3
cost: M
refs: [node-sweep-evaluates-along-its-path]
---

## Finding

A path sweep names each wall, strut, ring edge and ring vertex by the
place of the path leg it lies on (`RoleSeg::Leg(k)`, `RoleSeg::LegJoint(k)`;
`name_path_sweep`, `crates/editor-core/src/names/emit_sweep.rs`; the
"Path sweep legs" clause of `crates/editor-core/src/names/README.md`).
`k` counts the kernel's legs, a corner included, so filleting a corner
keeps every number; but inserting or deleting a leg of the path renames
every entity after it, and a selection made on a later leg follows the
number, not the leg.

A profile's segments are named by the step id that drew them
(`ProfilePieces`, `crates/editor-core/src/eval/anchor.rs`), and a loft's
sections by a `SectionId`. A path's legs could be named the same way,
by the path program's step ids read off its replay record, once a
`Node::Path`'s value carries them; the sweep evaluator does not read
them today (`wire_sweep`, `crates/editor-core/src/eval/wire.rs`).

Signed (PYDOOR sweep-eval lane).
