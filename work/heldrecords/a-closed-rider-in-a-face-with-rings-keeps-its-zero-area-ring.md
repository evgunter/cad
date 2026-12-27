---
id: a-closed-rider-in-a-face-with-rings-keeps-its-zero-area-ring
kind: issue
title: A closed rider inside a face with rings keeps the zero-area ring rather than divide the face, which would move the rings inside the disc to the new piece
status: open
opened: 2026-11-25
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

## 2026-12-27 — the body depends on which edge is parted first

Found by the review of PR 11874. A plate `[0,4]² × [0,1]` less a V-ring from below
whose circle lies in its top, and a short V-groove whose apex lies in the top
inside that circle's disc. Where the ring's circle is parted first, the face has no ring
yet and the disc is divided off; where the groove is, the face holds its slit as a
ring and the circle keeps the zero-area ring. So over the turns of the join's list
the result has 14 faces and 2 solids, or 13 faces and 1 solid, of one volume. Two
V-rings about one centre give 3 solids or 2. By `[topology.conventions]` the divided
body is the right one in each. Before PR 11874 a second edge in the divided face
refused in some of those turns, so one operation gave one body or a refusal.

A result that turns on the order of the join's list is more than the ring's
representation: this row's question is answered, the disc has to be divided off.
