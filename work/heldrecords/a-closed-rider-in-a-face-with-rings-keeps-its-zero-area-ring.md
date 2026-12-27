---
id: a-closed-rider-in-a-face-with-rings-keeps-its-zero-area-ring
kind: issue
title: A closed rider inside a face with rings keeps the zero-area ring rather than divide the face, which would move the rings inside the disc to the new piece
status: closed
opened: 2026-11-25
closed: 2026-12-27
pr: 11920
priority: P0
cost: M
---


Filed by `heldrecords/parting-division` from PR 7783's review (m2).

## What

`boolean/slit.rs` `part` divides a face along a closed conic lying
inside it (`divide_closed`) only where the face has no rings. A face
with a ring takes the zero-area ring arm instead: the rim's two
circles bound the one face. On a plane that builds sound: tiers 1, 3
and 3′, the closed-form volume, one edge–edge record
(`crates/sweep/tests/a_closed_rider_lying_in_a_face.rs`
`a_closed_rim_in_a_holed_plane_face_keeps_its_ring_recorded`, a pin's bore
outside the disc and at its centre). On a curved face the ring refuses
`CurvedFace`.

## The question

Whether the closed rider should divide a ringed face too, as it does
an unringed one. Then the disc becomes its own face, and each ring of
the face lying inside the disc moves to the new piece: a ring move
(`Body::ring_move`) read by which side of the rim each ring lies on.
That would make the closed rider one final state, a division, on
every face, and lift the curved ringed case off `CurvedFace`.

## 2026-12-06 — the ring refuses at its ties (PR 7481 on main)

With main's tier 3 the zero-area ring this row keeps is two coincident
circles tied at their vertex and curving alike, refused
`TiedVertexUnread { CurveAlike }`. The block bored outside or inside
the disc, less the ring, now refuses `ResultInvalid` with those ties
(`a_closed_rider_lying_in_a_face::a_closed_rim_in_a_holed_plane_face_keeps_its_ring_recorded`).
Moving the rings into the divided disc would make it build again.

## 2026-12-12 — the ring builds again, recorded (EMBEDCORNER `embedcorner/coincident-tie-to-gate`)

Tier 3 now hands two edges that leave a vertex along one curve to the
at-rest gate as a coincidence (DESIGN `[topology.tiers]` item 3), so the
zero-area ring's two circles no longer refuse `CurveAlike`. The parting
records them, and the difference builds again. It passes tier 3, holds
one edge–edge record, and has the bored block's volume less the ring's.
The row is re-pinned and renamed
`a_closed_rim_in_a_holed_plane_face_keeps_its_ring_recorded`; the
section above cites it under its new name. This row's question (divide a
ringed face too) stands.

## 2026-12-27 — one operation, two bodies; the disc is divided off

Found by the review of PR 11874 and run on plain main. A plate less a V-ring from
below whose circle lies in its top, and a short V-groove whose apex lies in the top
inside the circle: where the groove is parted first the face holds its slit as a
ring, so the circle kept the zero-area ring, and the block and the disc under the
circle were one solid that touches itself along it. By `[topology.conventions]`
they are two. With PR 11874 the other orders of the join build, and build the two, so
the body turned on the order. Two V-rings about one centre gave 2 solids for 3.

The parting divides a closed edge's disc off a face whatever rings the face has,
and every face that it divides, along a closed edge or a line, has its rings
homed by the reader that a fate cut uses (`fate::home_whole_rings`). So a V-ring with a
straight groove beside it builds too, which refused `Pieces(Overlapping)`: the
groove divided the face and left the ring on the piece without it.

The rows are `a_closed_rider_lying_in_a_face`'s
`a_closed_rim_divides_a_face_with_holes_and_each_goes_to_its_piece` and
`a_closed_rim_parted_second_divides_its_face`.
