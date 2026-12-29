---
id: the-boolean-builds-the-slit-on-a-curved-face-once-it-is-meshed-and-measured
kind: issue
title: Build the slit form on a curved face, retiring EdgeInFaceGap::CurvedFace, once the walk meshes it and props measure its ring
status: closed
opened: 2026-10-30
closed: 2026-12-26
branch: splice/span-lies
priority: P2
cost: E
---


`crates/topo/src/boolean/slit.rs`, `part_riders`, refuses
`EdgeInFaceGap::CurvedFace` where a line edge lies in a cylinder or
cone face and its material parts there, or a wall of it lies tangent to
the face (PR 6061). The parting itself builds on a curved face unchanged, and its
result passes tiers 3 and 3′; this was measured on PR 6061's first
commits, where `block ∖ trench`
(`crates/sweep/tests/a_keel_on_a_bores_ruling.rs`) built two keel edges
each bounding the bore. It refuses only because two consumers do not
read the result:

- `work/tesslane/the-walk-panics-on-a-slit-in-a-curved-face.md`: the open
  slit;
- `work/nearpoint/a-zero-area-ring-in-a-cylinder-face-measures-degenerate.md`:
  the closed ring.

Once both land, drop the `CurvedFace` gate and its variant, and re-pin
`a_keel_on_a_bores_ruling.rs`'s typed-refusal row and
`verbs_ga_r2_probes.rs`'s `p ∖ b` at their closed forms (`p ∖ b`:
`4π − 2·√0.91·0.36`).

## 2026-10-31 — rows PR 5793 moves onto this gap (CLEAVE)

PR 5793 reads an edge lying in a curved face by its crossings and by
vertex-on-edge records, and reads a conic on a sphere, cylinder or
cone, so these rows reach the `CurvedFace` refusal where they shipped
the one-edge form (several were red on main for it,
`work/tint/eighteen-sweep-slow-rows-are-red-on-main.md`). Each is owed
back at its parted form when the gate drops:

- `a_ruling_through_a_box_corner_edge.rs`,
  `a_wall_through_a_box_edge_builds_every_op_but_the_ring` and
  `a_post_through_the_near_wall_piece_refuses_the_ring`, `w ∖ b`: a
  ring of the near wall piece; the two v-f rests at the corner edge's
  ends land on the piece that holds them (the tests' checks before PR
  5793, under `…_records_the_rest_on_the_piece_that_holds_it` and
  `…_keeps_the_rests_on_their_piece`).
- `a_ruling_lying_on_a_wall.rs`
  `a_prism_edge_on_the_tubes_wall_builds_every_op_but_its_parting`,
  off a seam ruling, `t ∖ b` inside one face (a ring, census
  `(10, 18, 12, 2)` and two v-f rests on the one-edge form) and across
  the rim (a slit, `(9, 20, 13, 1)` with no record);
  `a_ruling_across_an_ellipse_builds_every_op_but_its_slit`, `t ∖ b`, a
  slit at `(9, 20, 13, 1)`.
- `a_pierce_held_in_a_curved_face.rs`: the plate (or slab) less the
  rod and square, in
  `a_cylinder_wall_holding_the_pierce_builds_in_every_op_and_order` and
  `a_wall_the_ruling_pierces_twice_builds_in_every_op_and_order`
  (`parts_curved`), at their closed forms with tier 3′ on the fold.
- `edges_lying_in_a_face_part_wherever_they_lie.rs`
  `a_keel_along_a_cylinder_floors_ruling_refuses_only_its_slit`,
  `A ∖ B`: two coincident keel edges at the closed form, the rod
  through the block and ending inside it.

## 2026-11-25 — divisions build; rings and slits still refuse (HELDRECORDS, `heldrecords/parting-division`)

The `CurvedFace` gate now refuses only partings that, all made, leave a
slit or a zero-area ring in a curved face (the edge's two copies bound
one face). A parting that divides the face builds. Of the rows above,
on `heldrecords/split-on` at `80f11deb86` with that change:

- built, at their closed forms with tier 3′ as each test reads it:
  `a_pierce_held_in_a_curved_face.rs`, both rows (`parts_curved`
  retired), and `edges_lying_in_a_face_part_wherever_they_lie.rs`
  `a_keel_along_a_cylinder_floors_ruling_divides_its_face` (renamed),
  the rod through the block and ending inside it, every op;
- still `CurvedFace`, rings or slits as named above:
  `a_ruling_through_a_box_corner_edge.rs` (both rows) and
  `a_ruling_lying_on_a_wall.rs` (both rows).

A wall tangent to a curved face now refuses `Tangent` rather than
`CurvedFace`: it bounds a cusp, a case this row does not cover
(`a_cylinder_through_a_hole_tangent_to_its_wall.rs`).

## 2026-12-09 — parked on the ring row (vetting lane)

Vetted against main `f1ad5e4675`. Of the two consumers this row waits
on, the slit's has landed
(`work/tesslane/the-walk-panics-on-a-slit-in-a-curved-face.md`, closed
2026-11-20, PR 7195) and the ring's has not
(`work/nearpoint/a-zero-area-ring-in-a-cylinder-face-measures-degenerate.md`,
open). The gate in `crates/topo/src/boolean/slit.rs` (the loop over
`curved` after the partings are made, refusing
`EdgeInFaceGap::CurvedFace` where a parting's two copies bound one face)
and the variant's own doc already name the ring row as the one it
retires on. So the row is waiting on a trigger, not dispatchable:
parked on that row.

## 2026-12-26 — a slit of the outline builds; the ring is left (SPLICE)

The gate refuses a zero-area ring, and a slit of a hole's loop, and no more. A
slit of a curved face's outer loop builds. Of the rows above:

- built, at their closed forms with tiers 3 and 3′:
  `a_ruling_lying_on_a_wall.rs`, `t ∖ b` across the rim and
  `a_ruling_across_an_ellipse_builds_every_op`, both at the census this row
  gives, `(9, 20, 13, 1)`, with the slit's one edge–edge record; and
  `a_keel_on_a_bores_ruling.rs`;
- still `CurvedFace`, rings: `a_ruling_through_a_box_corner_edge.rs`,
  `a_ruling_lying_on_a_wall.rs` `t ∖ b` inside one face, and
  `verbs_ga_r2_probes.rs` `p ∖ b`.

A slit of a **sphere's** face is refused at the finish instead:
`VolumeUncomputable`, `SphereLoop { LoopCusp }`, the measure reading the turn at
the slit's tip as a cusp (`edges_lying_in_a_face_part_wherever_they_lie.rs`
`an_arc_resting_in_a_cylinder_or_sphere_face_refuses_only_its_ring`, the V
turned −20°). That is owed with the ring.

## 2026-12-26 — closed: the ring builds too, and the gate is gone (SPLICE)

Built at their closed forms with tiers 3 and 3′, each with one edge–edge record
for each parted edge: `a_ruling_through_a_box_corner_edge.rs`, `w ∖ b` at all twelve
edges and with the post; `a_ruling_lying_on_a_wall.rs`, `t ∖ b` inside one
face, at `(10, 19, 12, 1)`; `verbs_ga_r2_probes.rs`, `p ∖ b` at
`4π − 2·√0.91·0.36`; and a V's arc inside a bore's wall
(`edges_lying_in_a_face_part_wherever_they_lie.rs`). The sphere's slit and ring
are left, and are
`work/nearpoint/a-sphere-face-with-a-zero-angle-corner-refuses-its-measure.md`'s.
