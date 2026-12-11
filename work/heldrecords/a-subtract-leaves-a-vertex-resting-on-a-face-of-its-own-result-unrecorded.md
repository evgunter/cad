---
id: a-subtract-leaves-a-vertex-resting-on-a-face-of-its-own-result-unrecorded
kind: issue
title: A pyramid hanging across a cavity, subtracted, leaves its tip resting on a face of the one result solid with no record: the flipped gate refuses it
status: open
opened: 2026-12-07
priority: P2
cost: M
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

A pyramid hanging across a cavity, `y − x`, at rest: the result is one
solid with the pyramid's tip resting on a face of it, and no record
of the touch. Today's gate finishes it; the flipped gate (variant (ii))
refuses `UnrecordedContact { VertexOnFace }` (vertex 17v1 on face 1v1
at (1.5, 1.0, 1.0)). Every ε.

Rows: `crates/topo/tests/a_vertex_read_by_two_sector_passes.rs` (the
panic at `a_vertex_read_by_two_sector_passes.rs:624`)
`a_touching_vertex_paired_on_the_face_builds_sound_in_every_op`,
`a_vertex_in_several_pairs_or_beside_nested_partners_reads_each_edge_once`,
`every_scene_builds_sound_or_refuses_typed_at_every_pose`;
`crates/topo/tests/a_vertex_read_again_classes_every_edge.rs`
`every_edge_a_vertex_read_again_reads_is_classed_against_the_germ`
(15 of 15 refused, "hanging across the cavity").

Same shape, a union: `crates/sweep/tests/rest_zip_admission.rs`
`the_reflex_site_off_the_pins_poses_never_ships_the_overlap_twice`
(`p ∪ q` at pure dRight (0.5, 0.5): `VertexOnFace` 23v3 on 1v1 with
`EdgeFaceOverlap`).

README tier 3 (iii): the op's defect, refused typed.
