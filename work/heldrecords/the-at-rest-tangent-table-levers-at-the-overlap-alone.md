---
id: the-at-rest-tangent-table-levers-at-the-overlap-alone
kind: issue
title: The at-rest tangent table levers its arms at the overlap alone, below the meet a record's touch is consumed over
status: closed
closed: 2026-12-15
opened: 2026-12-14
priority: P1
---


Found by the delta review of PR 8724 (`heldrecords/glued-meet`, MINOR-B,
2026-12-14).

## What

`boolean/mod.rs` `tangent_table_at_rest` → `contact_verify::tangent_locus_relation`
passes no reach, so the C4 table caps its lever arms at the overlap's own
extent (`contact_verify::table_extent`). The glue door, since PR 8724,
caps them at the larger of that extent and the two faces' meet's
diameter (`common_reach`, `ExtentBall::diameter`): the extent the touch
is used over (`crates/topo/README.md`, tier 3′). A record that reaches
rest by a route other than the door that decided it (a fold step's
given verdict, a merge, an import) is therefore certified below its
consumed extent. The review's mutant M3, the overlap's extent alone at
the door, under-reads `sweep review_4831_probes::p10_the_sliver_family`
at h = 3e-5. Door-glued pairs still confirm at rest, because the door
levers at least as far as the census.

## What was tried (PR 8724, not landed)

- The fix is small: a crate-internal `tangent_locus_relation_within`
  taking the reach, and `tangent_table_at_rest` passing `common_reach`
  for a line locus (not a circle, which the door levers at the circle's
  own extent). It builds.
- No pin was found cheaply. Two internally tangent walls sharing a
  3e-5 strip (`p10`'s geometry) leave no face–face record in an n-ary
  union. Two rods touching externally along a ruling, one 3e-5 tall,
  refuse in every member order (`a,b`, `a,c,b`, `b,c,a`) with
  `Escalated(Coincidence(Contact))`, `contact_tangent_second_order`
  1.8e-9 = κ_rel·h²/2 at κ_rel = 4: levered at the strip, not the meet.
  Two faces that only touch share a degenerate meet box, so
  `of_cover_boxed` may not widen the lever there. Which reading refuses
  (the door's table or the gate at rest) was not traced.
- Not measured.

## Owed

Give the at-rest reading the door's reach where the meet is derivable,
with a record that reaches rest by a non-door route as its pin; trace
the two-rod strip's refusal first; then measure over topo, sweep and
editor-core.

## 2026-12-15 — built (PR 9314, `heldrecords/at-rest-table-reach`)

`tangent_table_at_rest` reads the C4 table through
`contact_verify::tangent_locus_relation_within` with the two faces' meet
(`common_reach`) for a line locus, so its arms reach as the glue door's
do; the public `tangent_pair_relation` door does the same.

The two-rod strip was traced first. It is the glue door's table (the
only raiser of `Coincide::Contact`), not the gate at rest. Both rods'
seams lie on the touching ruling, so the pair meets only along a seam:
its meet is the strip itself by construction, and in band is the honest
reading. Main before PR 8724 refused the pose the same way (at the
sector side reading), so nothing moved and no new reading of the
consumed extent was needed.

The witness that moved is a disc 3e-5 thick on the plate's face, inside
one half-wall: the door glued it over the meet, and the census re-read
it at the ruling and refused `Census(Touch)`, joined directly or through
a fold step's given verdict. Pin:
`editor-core union_fold_face_face_touch::a_disc_on_the_plate_is_confirmed_at_rest_over_the_faces_meet`,
red with the reach removed.

Measured over topo, editor-core and sweep at the default ε and 1e-12
(slow set): one verdict moved, the same-solid census row of a
near-equal bore (δ three bands), whose second order now reads definite
over the walls' meet and finds the touch's cusp edges missing, a defect
in one solid. It is re-pinned as
`census::same_solid_tangent_lines::a_near_equal_bore_in_one_solid_reads_its_second_order_over_the_walls_meet`,
with δ one band still escalating. No Boolean verdict moved.
