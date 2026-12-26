---
id: a-void-past-a-straight-turns-inward-corner-refuses-as-an-unfinished-body
kind: issue
title: blend: a void in the material that two straight bands take past an inward corner is not read by the reach, and refuses as an unfinished body
status: closed
opened: 2026-12-25
closed: 2026-12-25
branch: band/round-rim-corner-carve
priority: P3
cost: M
refs: [a-round-rim-ends-at-no-mitre-and-no-patch]
---

At an inward corner of two straight edges, each band runs on past the other
edge's wall to the mitre. The reach (predicate 2) closes each band's window
at that wall's plane (`reach::straight_reach`), so the material between the
vertex and the mitre lies in neither band's region, and a face there is not
read.

**No wrong body comes out of a void.** (Of a blind hole one does: a hole's
end is no shell of its own, so nothing counted it.
`a-rounded-rim-builds-over-a-hole-beside-a-turn`.) The at-rest gate refuses, but in the kernel's
words and with no recourse: *the blended body is not a finished body: a
shell of a solid is placed where its other shells make the space it bounds
count as material −1 times, not 0 or 1*. Where a feature is in reach, a
person should read that the blend meets a face it does not round.

Measured on an L of two arms, both edges of its inward corner requested at
0.2 and at 0.3, with a cube of side 0.02 hollowed out 0.05 or 0.13
diagonally in from the corner and 0.015 to 0.05 under the top: every such
fillet and chamfer that takes some of the cube ends so. A cube past what
the bands take is carried through.

Where one of the two edges is round, `reach::past_turn_reach` adds what the
two bands take past the vertex, and the same void refuses
`FaceClearance` (`band_round_turn::a_void_past_an_inward_corner_is_read`).
It reads the two bands, the shared face and the seam's two ends, all of
which a straight turn has too, but its overrun and its mixed corners have
to be fitted in. Found while that corner was built.

## Closed

With `a-rounded-rim-builds-over-a-hole-beside-a-turn`: a straight corner takes
the same region as a round one (`reach::turn_reach`).
