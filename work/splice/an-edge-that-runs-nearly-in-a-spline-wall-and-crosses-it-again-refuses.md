---
id: an-edge-that-runs-nearly-in-a-spline-wall-and-crosses-it-again-refuses
kind: issue
title: An edge that leaves a spline wall's side nearly in the wall, and crosses the wall again at a shallow angle, refuses
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Two lofts through triangles, corner radii 1, 1.3 and 1 at heights 0, ½ and 1, the
second raised by 0.05 and turned from facing the first, their corner edges
crossing at the height `z`. Union and intersection refuse
`SplineCrossingUnsettled`, on a tree with
`a-sliver-at-the-floor-beside-an-end-on-a-walls-side-reaches-no-end` cured:

| ε | `z`, turn | why |
|---|---|---|
| 1e-9 | 0.225, 0.946; 0.277, 0.946; 0.325, 0.9 and 0.903; 0.389, 0.86 | `Spent`, 4,097 boxes |
| 1e-6 | 0.225, 0.946 | `Spent` |
| 1e-6 | 0.277, 0.903 and 0.946; 0.325, 0.9 and 0.903; 0.389, 0.86 | `Floor` |

Of twenty poses with the second raised by 0.05 the others pass this reading, and
so do all twenty with it raised by 0.2, at both ε.

At 1e-6, `z` 0.325 and turn 0.9, the box that refuses is at `t` 0.3466 on an edge
whose end on the wall's side is at 0.275, and at `u` 0.977 in the wall, inside its
side. The edge leaves the side nearly in the wall, and is within the band of it
there. By its place that is a second crossing at a shallow angle. **That is a
reading of the trace and was not checked** by finding the crossing. At `z` 0.277
and turn 0.946 the box is beside the end itself.

The answer it owes is the crossing where the angle parts it from the band, and a
refusal where it does not.
