---
id: a-rim-with-a-short-side-refuses-at-a-third-of-the-size-that-fits
kind: issue
title: "blend: a plate with a clipped corner, or an octagon, refuses its whole rim at a third of the size that fits"
status: open
opened: 2026-12-25
priority: P1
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

`band_face_closes::a_blunt_corners_short_side_runs_out` holds the third
outline to a size under today's refusal and to a refusal past the limit.

**A corner that points in, across from a nearly straight one, meets it too**
(2026-12-26). The outline (x, y; bulge) `(0.992329, 0.089934; 0.650135)
(-0.366498, 0.800867; 0) (-0.765194, 0.057641; 0) (-1.042488, -0.634309;
0.803142) (-0.331212, -0.467844; 0)`, its whole top rim chamfered at 0.1921.
At the third vertex the rim turns by 6° between two straight sides, so by the
same reading each band's window runs on far past it, until it meets what the
two bands at the last vertex take. It built until those were read
(`a-rounded-rim-builds-over-a-hole-beside-a-turn`).
