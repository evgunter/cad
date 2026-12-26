---
id: a-hole-past-an-inward-corner-refuses-as-if-in-the-strip-that-ends-there
kind: issue
title: "blend: a hole in a pocket's floor beside a corner that points in refuses, though the fillet or chamfer does not reach it"
status: open
opened: 2026-12-25
priority: P1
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
