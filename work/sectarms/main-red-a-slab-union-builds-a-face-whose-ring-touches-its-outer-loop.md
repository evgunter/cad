---
id: main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop
kind: issue
title: Main red (slow set): a union across a rod's touch on a plate builds a face whose ring touches its outer loop, and the two slab rows refuse since PR 10215
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-28
---

Found by EMBEDGATE, 2026-12-24.

## What

**The red:** in `crates/editor-core/tests/union_fold_face_face_touch.rs`,
`a_slab_across_the_line_leaves_the_touch_on_its_pieces` and
`a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side` refuse at
the step that joins the slab: `ResultInvalid`, two `RingMeetsOuter` findings,
`EdgesMeet`.

**The pose:** a rod stands against a plate's side, touching it along a line,
and a slab crosses both. On the slab's top and on its bottom the rod leaves a
hole, and the plate's side is part of the face's outer loop. The hole is
tangent to that side at one point, where the touch line passes through.

**The refusal is right.** DESIGN `[topology.tiers]`: a face's cycles do not
meet. PR 10215 says so for this case: "a touch refuses, and does not go to the
gate". So the edge–edge and face–face records at that point do not excuse it.

**The defect is the union's.** It builds the hole as a ring that touches the
outer loop. Where the two meet at a point, the face owes one cycle that passes
the point twice, through a vertex there.

## The cause of the red, checked

`topo::union` of the plate and rod with the slab, built on either side of
PR 10215's merge (`bdec82403b`), slab first and slab last, narrower than the
plate and wider:

| slab | the hole | before (`f57fda23e0`) | after (`bdec82403b`) |
|---|---|---|---|
| tilted, as in the two tests | an ellipse | builds, the hole a ring | refuses on both faces |
| level | a circle | refuses on both faces | refuses on both faces |

The finding is `RingMeetsOuter`, or `RingMeetsRing` where the slab is wider
than the plate and the plate leaves a hole of its own. The slab here crosses
only the walls; the one in the two tests also passes through the plate's top.
So PR 10215 made the check see on an ellipse what it already refused on a
circle. The union does not build the one cycle for a circle either.

## Before building it

`work/heldrecords/a-bridge-union-carries-a-touch-line-onto-two-edges-tangent-at-a-point-no-vertex-names.md`
(closed) ruled that such a touch needs **no vertex**: it stays a meeting of two
edge interiors, backed by its edge–edge record. Its body's face touches itself
in one cycle, which tier 3 allows. This one's are two cycles, so the vertex
owed here is one that ruling did not consider. Whoever builds this should
settle how the two fit.

Not checked: where in the join the vertex and the splice belong, and whether
an intersection or a subtraction builds such a ring.

## Closed 2026-12-28

Where a carried record says that two cycles of one face meet at a point, the
Boolean puts a vertex there on both and makes them one cycle
(`crates/topo/src/boolean/one_cycle.rs`, after the carry, which is the first
step that has both cells and the point). A cycle's touch with itself keeps
its record and gets no vertex, so the ruling on the bridge stands as it was.

Two more things kept the two rows red:

- a divided border edge was no longer found as the border of the region that
  the union had lost, so the pieces of the plate's face had no name;
- since PR 11770, the slab across the plate's whole face refused
  `JoinedTouchUnsettled`. It parts the recorded touch in two, and the check
  asked of the plate's piece above it and the rod's piece below it as if
  nothing were recorded of their two faces. A record that the op parted now
  states two pieces that each hold a part of it.

Rows: `crates/sweep/tests/two_cycles_of_a_face_that_touch_are_one.rs`.
Also `a_ring_and_a_rod_with_one_of_their_two_touches_on_record_refuse` in
`an_op_settles_how_the_pieces_it_joins_meet.rs`, and the names in every order
in `crates/editor-core/tests/union_fold_face_face_touch.rs`.
What is left: `a-round-part-joined-to-its-host-first-refuses-the-slab-across-both`,
`a-post-in-the-band-of-a-side-refuses-the-slab-in-three-of-four-orders`,
`a-faces-count-hangs-on-the-order-its-union-is-folded-in` and
`a-slab-over-two-rods-that-touch-at-their-seams-refuses-an-exact-zero-as-in-band`.
