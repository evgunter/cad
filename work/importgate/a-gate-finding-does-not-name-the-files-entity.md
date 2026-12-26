---
id: a-gate-finding-does-not-name-the-files-entity
kind: issue
title: step-import: a finding of the at-rest gate names the kernel's face or edge key, and not the record of the file it was built from
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## Finding

`StepImportError::TierInvalid` (`crates/step-import/src/error.rs`) ends every
finding of the import's gate at the file's door, and names the
`MANIFOLD_SOLID_BREP` where a solid was asked on its own. The finding itself
names `FaceKey`s, `EdgeKey`s and the like, in its `Debug`; the file's reader is
told that a face is inside-out, and not which `ADVANCED_FACE`.

The map exists, and the refusal does not read it. `SolidOrigins`
(`crates/step-import/src/origin.rs`) says what each face, edge and vertex
of one solid's body is of the file, by key, from the solid's assembly on:
through the merge and the join, a void's graft, and each instance's graft
into the assembled body. A finding on a placed copy is read under that
copy's instance (`PlacedInstance`).

## Repair shape

Give the gate's two callers in `crates/step-import/src/lib.rs` the table
of the body that they gate. `TierInvalid` then carries the records of each
finding, and its text names them.
