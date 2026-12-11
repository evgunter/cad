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

## Measured on main (2026-12-10, the residue trace)

Evidence from the residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`. The gate's
ask runs on main `e4ad0b1383`, logged and passed. Each refused pair carries
its trace: path and split reason, both cell regions, what `parted_on_faces`
read, the shared set and both cells' `Local`, and the two carriers sampled
over the cells (`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

`topo` `three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order`
holds no record, so the gate asks it, and the ask refuses `Budget(Depth)`
(runs 48535366431 and 48542494378). The refused pair is Plane `8v7` against
Plane `20v3`, at 90°, sharing nothing (`distance:lo-at-or-below-zero:shares-nothing`).
Their carriers' samples over the depth-40 cells (9e-4) meet to 1.5e-5 at
(1.5, 1.0, 1.7). That is this row's unrecorded vertex-on-edge point, so
until the union records it, the gate's walk reads the touch as two faces
that share nothing and halves to the depth floor. Its solid holds no two
vertices on one point key.
