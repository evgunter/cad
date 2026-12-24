---
id: a-subtract-leaves-a-vertex-resting-on-a-face-of-its-own-result-unrecorded
kind: issue
title: A union at a reflex tangent site leaves a vertex on a face of its own result unrecorded; the subtract that did the same records it
status: open
opened: 2026-12-07
priority: P2
cost: M
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

`crates/sweep/tests/rest_zip_admission.rs`
`the_reflex_site_off_the_pins_poses_never_ships_the_overlap_twice`:
`p ∪ q` at pure dRight (0.5, 0.5) leaves a vertex of the result on a face
of it, and an edge in that face, with no record of either. The flipped
gate (variant (ii)) refuses `UnrecordedContact { VertexOnFace }` (23v3 on
1v1) with `EdgeFaceOverlap`; today's gate finishes it.

README tier 3 (iii): the op's defect, refused typed. Not traced, and not
re-measured since 2026-12-07.

## 2026-12-23: the subtract this row also held is fixed (EMBEDGATE)

A pyramid hanging across a cavity, `y − x`, kept its tip on the top with
no record. Its zip fuses the two pits' tips, and `boolean::ops::carry_rows`
dropped the vertex-on-face record of every vertex a zip fused, though the
top is no face of that seam. It drops one only where the vertex bounds a piece of the cut face (`boolean::ops::place_found`). The four topo
rows this row listed pass on the gate branch with it, and
`crates/topo/tests/a_fused_tip_rests_on_a_face_its_seam_leaves_alone.rs`
pins the records on main. Logging every row the change reads, the union
above reaches none, so its missing record has another cause.
