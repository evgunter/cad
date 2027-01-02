---
id: a-rim-on-a-spun-balls-seam-ships-one-edge-tier-3-prime-cannot-read
kind: issue
title: A keel's rim on a revolved ball whose vertex rests on the seam meridian is asked of no face by the parting and ships one edge, which tier 3′ reads as a boundary crossing itself, undecided
status: closed
opened: 2026-11-25
closed: 2026-12-26
priority: P1
cost: M
branch: parting/rim-on-a-seam
---


Found by `heldrecords/parting-division` (2026-11-25), on
`heldrecords/split-on` at `80f11deb86`, default ε. The parting never
reaches this edge, so it is the same on the base.

## Witness

The ball of radius `√2` revolved about `y` from the half-disc
`(0, −√2) → (0, √2)` (bulge 1), less the full revolve about `y` of the
triangle `(√2·sin .4, √2·cos .4), (.45, 1.15), (.7, 1.05)` turned 1 rad
about `z`. The triangle's apex sweeps the circle of angular radius 0.4
about `(−sin 1, cos 1, 0)` on the sphere, and both its cones go into the
ball. `B ∖ A` builds one solid at the closed form `11.761815046932…`,
tier 3 passes, and tier 3′ refuses
`BoundaryCrossesItselfUndecided { witness: (−0.7985, 1.1672, 0), why: Curved(Unreadable) }`.
The records are a vertex-on-edge record of the rim's vertex on the
ball's seam edge and an edge-edge record of the seam and the rim.

## What

`boolean/slit.rs` `riders` asks the rim (one closed edge, its vertex
on the seam meridian) of both of the ball's faces and returns no face
for it. So the rim keeps one edge where both its faces leave its line
into the sphere's material, the form the parting exists to replace
(`crates/topo/README.md`, tier 3). The same keel turned 1.2 or 0.3
about `x` is asked and parted, and builds sound
(`crates/sweep/tests/a_closed_rider_lying_in_a_face.rs`
`a_rim_on_a_sphere_divides_its_face`).

## Done when

`holding` says why it holds no piece of the rim (the crossing at the
rim's own vertex is the likely suspect), and the witness parts or
refuses typed.

## Closed (2026-12-26)

**Reproduced on main `23036757e`**, with one correction to the pose. The
revolved ball's seam runs at `x > 0` there, so the keel meets it turned
−1 (and −2) about `z`; turned +1 its rim is clear of the seam and parts.
At −1 and −2 the difference had 4 faces, 7 edges and 5 vertices at the
closed-form volume, and tier 3 passed it.

**The cause.** The rim crosses the seam twice, once at its own vertex,
and one edge-edge record names both meetings. `slit::crossing_named`
refused the whole record (`EndOnBoundary`) for the meeting at the rim's
end, and `slit::cuts` passed that refusal over. So `holding` read the rim
as one uncut piece, by its midpoint. That is the second crossing, a point
on the seam, which the face does not hold inside.

**A second class with the same cause.** With the rim off-centre from the
seam's plane (the keel turned −1 about `z`, then 0.3 about `y`, and spun
about its own axis until its vertex is on the seam), main refused
`EdgeInFace { gap: Unplaced }`. It did so in all 60 such poses that the
review measured. They build now.

**The fix**, in `boolean/slit.rs`:

- `crossing_named` passes over a meeting at the edge's own end where the
  end's own record, or structure, places it there (`end_placed`), and
  keeps the record's other meetings. A record whose every meeting is at a
  placed end names no crossing. `divide` reads by the same function, so
  the rim divides at the second crossing, and its vertex joins on the
  seam as before.
- `cuts` returns a `Cuts`, which holds the first crossing it could not
  read beside the ones it read. Where one is unread and both the edge's
  faces go into the face's material, the op refuses with that gap: by
  `divide` where a piece reads in the face, and by `holding` where none
  does. Both were silent.

In both classes the difference now has 5 faces, 11 edges, 8 vertices and
two edge-edge records, as where the rim's vertex is clear of the seam, at
the same volume, and passes tier 3′. Pinned in
`a_rim_whose_vertex_rests_on_the_seam_it_crosses_again_divides_its_face`,
`a_rims_own_vertex_does_not_change_the_faces_it_divides`, and in `slit.rs`
`a_crossing_not_read_refuses_where_no_piece_reads_in`,
`a_crossing_not_read_goes_to_the_division_where_a_piece_reads_in` and
`an_end_placed_by_its_record_misses_no_crossing`.

**On main `f563aab9b1` (2027-01-02), measured again.** Main had come to ask a
piece whose middle is on the boundary again at its quarter points, so the
first class refused `EdgeInFace { gap: Unrecorded }` there and shipped
nothing wrong. The second refused at the gate. Both build with the fix.
