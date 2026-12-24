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

No map from a key of the gated body to a record exists. `assemble_solid`
(`crates/step-import/src/assemble.rs`) returns the faces it built by record,
and that map is dropped in `build_one_shell`, before the import joins edges
and merges faces. A void's shell is grafted into its solid, and each instance
into the assembled body, under fresh keys, and `topo::graft_disjoint` returns
the solid's key alone. No map is kept for edges or vertices.

## Repair shape

Carry `FaceKey -> record` (and `EdgeKey -> record`) from the assembly through
the join, the merge (a merged face has several records) and the graft, which
would have to return its key correspondence. `TierInvalid` then carries the
records of each finding, and its text names them.
