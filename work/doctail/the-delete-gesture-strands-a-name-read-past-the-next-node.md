---
id: the-delete-gesture-strands-a-name-read-past-the-next-node
kind: issue
title: The delete gesture returns a carried name only through placements: a later feature that names an entity past a mirror, a draft or a second blend is stranded
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: doctail/delete-hands-over
---

Found building the draft's document tests (PR 10322). Measured, with the
delete gesture (`continuation::splice`, then its `apply`):

- block, chamfer `F1`, chamfer `F2` of `F1`, chamfer `F3` of `F2` whose
  edge is one of the block's. Delete `F1`: `F3` refuses `SelectResolve`
  ("no longer resolves"). Its name for the edge still passes through
  `F1`, which `F2` no longer reads.
- block, chamfer `F1`, mirror `M` of `F1`, chamfer of `M` at one of the
  block's edges. Delete `F1`: the last chamfer refuses ("is stranded").
- the same with a draft in the mirror's place.

A selection in the deleted node's own body is handed over, and its names
return to what they carried. A name read one node further on is rebound
only where the chain starts at a placement whose source was handed over:
`splice` collects `handed_sources` for the `Source` seat alone, and
`rebinds` (`crates/editor-core/src/continuation.rs`) walks from those.

DM6 (`crates/editor-core/REFERENCES.md`) says that a name the node carried
returns to what it carried, and draws no such line.

**Done when** each of the three builds after the delete, with the edge
selected as the block names it, or DM6 says which names strand.
