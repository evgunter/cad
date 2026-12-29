---
id: a-point-a-face-passes-twice-with-one-pass-along-the-shared-edge-is-read-at-no-depth
kind: issue
title: A point a face passes twice, one pass along the shared edge, is read at no depth: the pair refuses Departure at once
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

Measured on `embedgate/gate` at `fa3f767035`, `f64`, ε 1e-9. `sweep::all pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`, case "Lbot cyl fib4 psi=0.9 seam cp S": the finish gate refuses the body, cylinder `7v5` against plane `12v1` across the ellipse they share (`32v1`), `Uncertified`, `Departure`. It refuses alike at 1e-12. At 1e-6 the test pins the subtraction's own refusal, so nothing is asked.

**The point.** The body stores two vertices, `22v1` and `23v1`, at (1, 1, 0) exactly. The question reads them under one name, and the cylinder's loop passes it twice, so every cell there holds four walls however small it is: ellipses `18v5`, `30v1`, `32v1` and the line `5v1`.

**Where it refuses.** `beside_curve` (`crates/topo/src/injective.rs:13488`): `unread_corners` finds no reading of the four walls together and types the vertex `Structural`. `stuck_together` then refuses the pair at once, in a cell 0.39 by 1.0 in the chart.

**The body is valid there.** The walls' headings on the cylinder about the point, by hand from the stored carriers, in degrees:

| wall | heading |
|---|---|
| `18v5` | -29.9 |
| `30v1` | -116.7 |
| `32v1`, shared with plane `12v1` | -128.4 |
| `5v1`, shared with cylinder `8v3` | 180 |

- One pass is between `18v5` and `30v1`, 86.8 wide, and lies above `z = 0`. The other is between `32v1` and `5v1`, 51.6 wide, and lies below it. They stand 11.8 apart.
- `12v1` lies in `z = 0`, so its carrier parts both: the first pass at the vertex alone, the second along `32v1`.

**Two pairs refuse**, each pair of the body's faces asked alone: `7v5`/`12v1` across `32v1`, and `7v5`/`8v3` across `5v1`. `8v3` is on the same cylinder, 128.4 wide on the other side of `5v1`, and the first pass stands 81 clear of it.

**Freeing them leaves the test red.** Past the gate the mesher refuses the same face: `tesslane/main-red-the-cylinder-face-with-two-vertices-on-one-point-fails-its-triangulation`.

## A cone's wall split at its seam (2026-12-29)

`mesh` `reach_probes::a_cone_face_met_on_its_axis_meshes_at_every_delta`, on main at
`8e8afd57a5` with PRs 12098 and 10686, at 1e-9 and 1.37e-12. A 30° cone and a box whose
edge crosses its axis, both unions and the cone less the box. At `s` = 0.3 every body is
embedded. **At 0.6 all three refuse** `Uncertified`, `Departure`, all 40 depths spent, at
(0, 1.178, -0.520), where the box's edge plane leaves the cone's seam. There the box's
one plane goes out through the cone's base, and the wall is two faces.

The larger face passes that vertex twice, since the seam above it is an edge of the face
on both sides:

| pass | its walls | in the chart |
|---|---|---|
| at `u = -π` | the seam above, and the seam below, **shared** with the smaller face | one straight line |
| at `u = π` | the seam above, and the ellipse | a corner |

Three pairs meet there: the two faces of the wall along the seam below, the larger with
the box's plane at the vertex alone, and the larger with the base.

So this body adds a pass of **two straight lines on a chart**, which
`visit_reads` takes on a plane alone. It is one side, and not a corner.

## Next

Not before the reviews of PR 10411, whose counting argument this rests on. That PR reads one corner a visit at a vertex shared alone. Here the pass holding the shared edge is to be read by the reader of a corner on a shared edge, and the other by the vertex's quadrant, each at its own order. Not tried.

The proof has to say:

1. The passes' parts together are the face's whole part of the cell. Where a further pass or an island can lie in it, it refuses.
2. Each pass is parted from the other face, not only from that face's nearest pass. The shared edge's concession covers its own pass alone; the other has the vertex's, inside the same one ε.
3. A shared-edge reader admits another pass's walls only once that pass is read by its own reader, and `unread_corners` still says "at every depth" where a pass has none.

Must refuse: the first pass dipping through the plane; the passes swapped over; the shared edge's far end coming back into the cell; two passes that overlap at the point.
