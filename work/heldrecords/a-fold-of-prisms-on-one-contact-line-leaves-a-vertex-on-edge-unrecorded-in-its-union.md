---
id: a-fold-of-prisms-on-one-contact-line-leaves-a-vertex-on-edge-unrecorded-in-its-union
kind: issue
title: A fold of prisms touching along one line builds a union holding a vertex on an edge (or on a face) that no record backs: the flipped gate refuses it
status: open
opened: 2026-12-07
priority: P2
cost: M
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

Prisms and a plate touching along one line, folded member by member
into one union: at a step past the first the result holds a vertex on
an edge, or on a face, of the one result solid that no record backs.
Today's gate reads only the records it is handed, so the step
finishes; the flipped gate (variant (ii), only findings inside one
solid refuse) refuses it `UnrecordedContact { VertexOnEdge }` (with
`EdgeEdgeOverlap`), or `VertexOnFace` with `EdgeFaceOverlap`. Every ε.

Rows (`crates/topo/tests/three_solids_on_one_line.rs`, 12):
`three_prisms_touching_along_one_line_build_one_body_in_every_member_order`
(the panic at `three_solids_on_one_line.rs:476`, member order
`[3, 2, 1, 0]`, step 3, vertex 4v1 on edge 36v1 at (1.5, 1.0, 1.81)),
`four_prisms_…`, `three_prisms_flush_…_undeclared_…`,
`a_prism_moved_off_the_line_…`, `a_prism_tilted_within_the_zero_…`,
`a_third_prism_crossing_the_wedges_…`, `an_edge_crossing_both_wedges_…`,
`pierces_of_one_point_…`, `the_carried_fold_passes_three_prime_…`,
`a_contact_line_in_a_face_of_the_other_…`, `a_prism_against_a_contact_line_on_a_bisector_…`,
`a_prism_whose_face_holds_the_line_…`; and
`crates/editor-core/tests/union_member_orders_decide_alike.rs`
`a_vertex_row_is_the_unions_once_in_every_member_order` (vertex on
edge at (1.5, 1.0, 1.7)).

README tier 3 (iii): a contact inside one op's result is that op's
defect. The step's union, or the carry of the earlier steps' records
into it, does not record the touch it leaves.
