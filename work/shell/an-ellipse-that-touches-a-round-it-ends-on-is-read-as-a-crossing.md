---
id: an-ellipse-that-touches-a-round-it-ends-on-is-read-as-a-crossing
kind: issue
title: A 60 m drafted cup with one sharp corner and a rounded floor cannot always be shelled, because the wall round's ellipse touches the floor round and is read as crossing it
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Finding

A drafted cup, `long` long, `long / 1.5` wide and `long / 2` high, with three
of its four wall corners rounded at `long / 15`, the fourth sharp, and the
floor edges between two rounded corners rounded with them. Shelled open at its
mouth and closed, it can refuse with

> two edges move one corner of the face to points 1.571e-7 m apart

(60 m, drafts of -5, -5, -9 and -2 degrees). Over seven sets of drafts, three
walls and three placements, 84 shells for each length:

| tolerance | length | refuse so |
|---|---|---|
| 1e-9 | 60 m | 15 |
| 1e-9 | 20 m | 5 |
| 1e-9 | 60 mm, 2 m, 6 m | 0 |
| 1.37e-12 | 60 mm | 17 |
| 1.37e-12 | 2 m | 58 |

The 6 and 20 m figures are of a 2 m cup at a tolerance as much tighter. Main
refused these before
`a-newton-toward-a-touch-reads-a-crossing-at-a-tight-tolerance` was mended too.
Measured by the review of PR 10829 (`REPORT.md` and
`crates/sweep/examples/review_10829_probe.rs` on `shell/review-10829`).

## Where it comes from

The wall round meets the unrounded floor in an ellipse, in the floor's plane.
The floor round beside it is a cylinder tangent to that plane along a line, so
the ellipse touches the cylinder where it crosses that line. `analytic_root`
(`crates/topo/src/offset_derive.rs`) asks `geom_brep::curve_face::pose` whether
the two touch, and `pose` has no closed form for this pair: it answers
`Isolated`, and the Newton's end beside the touch is taken as a crossing. Three
of the refusals were traced to the pair; that it is a touch is by the argument
above.

`pose` names no touch for these either, and no part is known that needs one:
anything against a torus, a circle against a cone, an ellipse against a sphere.

## Done when

The 84 shells build at 60 m at the default tolerance, and at 60 mm and 2 m at
1.37e-12.

A conic whose plane is tangent to a cylinder or a cone touches it where the
conic crosses the ruling the two share, at up to two points, so
`Pose::Tangent`, which holds one, does not state it as it is. `pose` is read by
the boolean and the import as well, so the answer belongs in C5's table and not
beside the offset's Newton.
