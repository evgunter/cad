---
id: a-rim-with-a-short-side-refuses-at-a-third-of-the-size-that-fits
kind: issue
title: "blend: a plate with a clipped corner, or an octagon, refuses its whole rim at a third of the size that fits"
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-26
branch: band/round-rim-corner-carve
cost: M
refs: [a-triangles-whole-rim-filleted-past-its-incircle-builds-a-body-that-no-mesh-accepts, the-reach-refuses-two-bands-a-little-apart-on-a-plane]
---

The whole top rim of a plate whose outline has a short side between two
blunt corners refuses `FaceClearance`, "the band of another chain of the
request cannot be certified clear of the material its band removes", far
under the size at which the face closes. Both verbs refuse at one size.

Measured 2026-12-25 at ε 1e-9, walls square, 4 high:

| outline | the face closes at | builds up to | share |
|---|---|---|---|
| 2 by 2, one corner clipped by 0.2 | 0.341 | 0.100 | 0.29 |
| a regular octagon of radius 1 | 0.924 | 0.271 | 0.29 |
| (0, 0), (0.9, 0), (1, 0.15), (0, 1) | 0.127 | 0.082 | 0.65 |

The first is an ordinary plate, and a person who rounds it is told that two
bands collide which do not touch. A smaller size builds; the size that fits
is refused.

By reading, not traced: the two sides beside the short one share no vertex,
so each band is metered against the other's surface, over a window that runs
on past its edge's end by the run of its section along the wall that it ends
in (`reach::straight_reach`, `pad`). At a mitre the band ends at the seam,
well before. The window at a turn with a round rim ends at the edge's own end
and leaves what lies past it to a region of its own
(`reach::turn_reach`), which is exact. A corner of two lines could take
the same.

## Closed

At a mitre that points out each band now ends in the mitre's plane, and square
to its edge at the edge's end; what a leaning third edge brings past both ends
is all that is left of `pad` there (`reach::straight_reach`). The clipped
plate, the octagon and the third outline build to 0.98 of the size at which
their face closes, both verbs (`band_face_closes::a_short_side_runs_out`), as
do two plates with a clip and an arched side.

It was cured with `a-rounded-rim-builds-over-a-hole-beside-a-turn`, which
could not land without it: the round wall that cut a straight side's reach by
its whole circle, and let wrong bodies through, also kept that side from
meeting a clip's long window.

It covers corners that mitre. Where the two walls lean unequally the corner is
an overrun and its window is as it was:
`a-drafted-plate-with-a-clipped-corner-refuses-at-a-third-of-the-size-that-fits`.
