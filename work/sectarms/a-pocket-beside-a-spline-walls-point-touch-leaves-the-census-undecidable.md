---
id: a-pocket-beside-a-spline-walls-point-touch-leaves-the-census-undecidable
kind: issue
title: A slab with a pocket a few centimetres from a barrel's touch unions right, and the census of the result is undecidable
status: closed
opened: 2026-12-26
closed: 2026-12-29
pr: 12097
priority: P1
cost: M
---

Found by the review of PR 10998. The barrel of
`crates/sweep/tests/a_barrel_standing_on_a_slanted_plane.rs` stands on a slab
with a pocket in its near face, 5 cm from the touch. The union is right: two
solids, one record, and the volume. `validate_pseudomanifold` over its record
then answers `CensusUndecidable` (`MayOverlap`), for the barrel's wall against
faces of the pocket. With the pocket 30 cm off it reads the body clear. The row
`a_pocket_beside_the_touch_…` holds both.

Nothing built is wrong: a later Boolean on the union gives the right volume,
and whoever asks for the census gets the typed refusal. What is lost is that a
right body cannot be certified at rest.

The cause: the pocket's walls end on the slab's near plane, the barrel's wall
stands about 1 mm off that plane there, and the cover that the backstop reads
the wall by (its net cut eight ways a knot span,
`crates/topo/src/cover/cut_net.rs`) stands further off the wall than that. No
finer cut clears a pocket that is nearer still. A cover alone cannot: along the
plane's normal the wall and the pocket's walls both reach the plane.

What would read it is the touch's certificate, which already says that outside
a ball of `arc` about the point the wall is more than `m` from the plane. A
face of the slab that lies on the plane or behind it, and clear of that ball,
is then clear of the wall. The place is `census/face_pair.rs::faces_parted`'s
caller, with the record in hand.

It is older than that PR: with the pocket over the touch, so that there is
none, main's census answers the same.

Closed by PR 12097: the touch's certificate clears such a face
(`point::clear_beside_touch`), and the pocket reads clear from 3 cm and
nearer.
