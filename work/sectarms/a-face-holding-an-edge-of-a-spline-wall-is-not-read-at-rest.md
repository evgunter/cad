---
id: a-face-holding-an-edge-of-a-spline-wall-is-not-read-at-rest
kind: issue
title: A union that rests a block's face on a loft's widest ring edge refuses FaceThroughEdgeWedgeUndecided: the finish reads that touch by planes and rulings only
status: open
opened: 2026-12-26
priority: P1
cost: M
---

A block whose face `x = 1.4` holds a loft's widest edge from outside, united
with the loft, refuses at the finish: `ResultInvalid` with
`FaceThroughEdgeWedgeUndecided { why: Curved(Unreadable) }`. Three poses,
each the same at ε 1e-9, 1.37e-12 and 1e-6 (square sections a metre apart
from `z = 0`, the block `x` 1.4 to 3.4, `y` ±3, `z` −1 to 3):

| Loft | Half-widths | Degree | Volume owed |
| --- | --- | --- | --- |
| belly | 1, 1.4, 1 | 1 | 48 + 11.62667 = 59.62667 |
| frustum, on its rim | 1, 1.4 | 1 | 48 + 5.81333 = 53.81333 |
| flare, on its rim | 1, 1.1, 1.4 | 2 | 48 + 10.38463 = 58.38463 |

The two solids touch along a segment and share no volume. The boolean gets
to the finish on its own: the edge touches the face from outside its wedge,
so nothing is parted.

The site is `Link::touch_on_edge` (`crates/topo/src/census.rs`), which the
census asks what an edge's two faces say against a face the edge lies in. It
gathers each face's sector by its plane. A cylinder's or a cone's face along
a ruling is read by its chord beside it (`Link::chord_on_edge`). A spline
wall has neither, so the reading is `Unreadable`.

The answer is at hand where the edge is a side of the wall's chart and the
face is a plane: the boolean reads the wall's side of the plane from the
control points beside the edge (`spline_wall_inside` in
`crates/topo/src/boolean/slit.rs`, `geom_brep::chart_singularity::row_beside`),
all along the edge. Both walls on the face's empty side is a touch.
