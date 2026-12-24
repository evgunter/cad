---
id: a-union-bridging-rods-or-a-slab-across-their-touch-line-leaves-the-tangent-line-unrecorded
kind: issue
title: A union bridging two rods, or a slab folded across their touch line, leaves the face-face tangent line and its edge crossings unrecorded inside one solid
status: open
opened: 2026-12-07
priority: P2
cost: M
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

Two rods resting on each other along a line, bridged by a union into
one solid: the face–face tangent line and the edge crossings along it
are unrecorded. Today's gate finishes the result; the flipped gate
(variant (ii)) refuses `UnrecordedContact { EdgeEdgeCross }` and
`FaceFaceTangent`. 1e-6 and 1e-12 (sweep's fast set at 1e-12).

Rows: `crates/sweep/tests/face_face_touch.rs` (the panic at
`face_face_touch.rs:957`, "∪ bridge, gap 0")
`a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes`,
`the_void_and_material_pinches_read_alike_at_every_pose`; and the fold
in `crates/editor-core/tests/union_fold_face_face_touch.rs`
`a_slab_across_the_line_leaves_the_touch_on_its_pieces` (`:314`),
`a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side`
(`:586`).

The 2026-11-18 measurement named this class ("the bridged rods'
unrecorded tangent line") and filed no row for it.
`a-carried-line-contact-an-op-cuts-is-dropped.md` (fixed by PR 10042) was the
carried line an intersect or subtract cuts; this is the union's own.
