---
id: a-hole-past-an-inward-corner-refuses-as-if-in-the-strip-that-ends-there
kind: issue
title: "blend: the foot of a boss refuses a fillet and a chamfer for a bolt hole in line with one of its sides, however far off"
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P0
cost: M
refs: [a-rounded-rim-builds-over-a-hole-beside-a-turn]
---

A flat face with a small hole in it, and a fillet or chamfer of the face's
whole rim. Where a corner of the rim points into the face, the lines of its
two sides run on past it across the face. A hole on such a line, nearer to it
than the size, refuses `RingClearance`: *a ring or edge lies in the part of a
face the blend buries under the material it adds*. The blend does not come near
the hole. A smaller size builds, down to the hole's distance from a line that
is not there.

**The witness** (2026-12-25, main's reach): a pocket 1 deep in a block, its
outline (x, y; bulge) `(1.307507, 0.715792; 0) (-0.955074, 0.952203; 0)
(-0.502154, 0.071331; 0) (-1.324662, -0.296554; 0.620032) (-0.272361,
-1.208752; -0.341648)`, the floor's rim chamfered at 0.05802, and a hole 0.002
wide through the floor at `(-0.393845, 0.114808)`. The hole stands 0.0568
clear of the chamfer. Seven of about 480 holes in random pocket floors refuse
so.

**The cause**, read in the source: `surgery::strip_reading` and arm (a) of
`ring_clearance_pass` read a ring across the edge alone, by its distance from
the trim's line. The doc says why that is enough: a ring of the support lies
within the support's own extent, which the band spans. At a corner that points
in it does not.

**What would close it**: the ring read along the edge as well, to the edge's
own end, with what lies past it read against `reach::turn_reach`'s region.

## Read 2026-12-26 (nothing run)

Which of the two reads refuses the witness: arm (a)'s own trimline read, and
not `surgery::strip_reading`. `ring_clearance_pass` calls `strip_reading` only
where the band is cut off at both its ends (`takes`, two `SliverOrigin::CutOff`
for the edge), and `battery::strip_decided` only for a chain of one link that
no other requested edge meets. On a whole rim each band ends in turns, so
neither holds. The ring goes straight to `piece_along(.., origin, m)` against
the unbounded trimline, and is let past only if wholly behind the edge's line
(`behind`) or beyond the trim.

So a change to `strip_reading` alone would not move this witness. The read
along the edge has to go in that second path of arm (a). A pattern is beside
it: `strip_clearance` (arm (d)) already reads outer edges and requested rings
along the edge too, between the stations and feet of its `chord`. That one
over-reads oblique edges
(`a-concave-rim-round-a-skewed-boss-refuses-clearance-at-a-gap-below-minus-its-setback`).

## It is ordinary round a boss or a pocket (2026-12-29)

Round the foot of a boss, or the mouth of a pocket, every corner points into
the face that is blended, so the face goes on past the end of every side. A
bolt hole in line with a side of the boss refuses, however far off it is: a
skewed post's foot, chamfered at 0.188, refuses for a hole 2.04 clear of it.

A hole or a second boss, square or round and 0.02 to 0.4 across its half, was
drawn at random beside the foot or the mouth of five outlines (a square with
one clip and with four, a triangle, a skewed post, a slot), in place and
turned, both verbs, at sizes 0.03 to 0.6. Of 6,082 that a reading of its own
in the plane calls clear, 4,524 build, each of the right volume, and 1,545
refuse `RingClearance`, which is one in four. (13 more refuse `FaceClearance`,
in turned poses.) All 878 that do meet the blend refuse. None of the
refusals is on the slot, whose rim is one closed chain and is read by another
arm.

So the read along the edge is owed for these first. `strip_clearance` has it
for an outer cycle and for a ring with a requested edge, with the edge's own
directions and an arc's; a ring with none needs the same reading, beside the
one that finds a ring wholly inside a strip.

## Round a boss it is the ordinary case (2026-12-29)

Round a boss's foot, or a pocket's mouth, every corner points into the face
that is blended, so the face runs on past the end of every side.

**The plainest witness**: a block 13 by 11, a post 2 by 2 on it, one round
bolt hole of radius 0.3 at (5, 0.1), the post's front side running from (0, 0)
to (2, 0). The post's foot, chamfered or filleted at 0.4, refuses
`RingClearance` for the hole, which stands 2.7 from the post. Of holes and
second bosses drawn at random beside such a foot or mouth, 6,082 were clear of
the blend, and 1,545 of them refused so: one in four.

## Closed

Arm (a) of `surgery::ring_clearance_pass` still reads a ring against the
trimline first. A ring that the line, run on for ever, does meet is then read
against what the band takes, the strip between the edge's two stations and
their feet, by the reader that the outer cycle has (`surgery::ChordStrip`). It
is clear where every piece of it stands definitely apart. A ring lies on the
face and goes round no material of it, so it meets the strip with an edge or
lies wholly inside, and neither stands apart.

The reader itself is sharper, for both: it knows the slant of the strip's ends,
which counts beside a sharp corner, and the directions from a round hole's
centre to the strip's corners, so a straight edge and a disc are each told
apart wherever they are apart.

Held to volumes by `crates/sweep/tests/band_bolt_holes.rs`.
