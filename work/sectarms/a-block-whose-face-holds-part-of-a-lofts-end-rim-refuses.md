---
id: a-block-whose-face-holds-part-of-a-lofts-end-rim-refuses
kind: issue
title: A block whose side holds part of a loft's end rim, and ends partway along it, refuses the union, the difference and the common part
status: open
opened: 2026-12-25
priority: P0
cost: M
---

A normal pair on round numbers. The loft has square sections of half-width
1, 1.4, 1 at z = 0, 1, 2, degree 2 (volume 12.949333). The block bites into
the side x > 0 and rises past the loft's top, z in [0.9, 3], x up to 3. The
loft's top rim runs along x = 1. The same answers on main (`98505a87c`) at eps 1e-6,
1e-9 and 1e-12.

| Block | Union, loft less block | Block less loft | Common part |
| --- | --- | --- | --- |
| x from 1, y in [0, 0.9] | `EdgeInFace { SplineFace }` | builds, 3.504120 | `ResultInvalid` |
| x from 1, y in [0, 1] | `EdgeInFace { SplineFace }` | builds, 3.893467 | `ResultInvalid` |
| x from 1, y in [-1, 1] | `EdgeInFace { SplineFace }` | builds, 7.786933 | builds, 0.613067 |
| x from 1, y in [-2, 2], holding the whole rim | builds | builds | builds, 0.815520 |
| x from 1, y in [0, 1], z up to 1.9 | builds | builds | builds, 0.302667 |
| x from 0.9, y in [0, 1] | builds | builds | builds, 0.416533 |

z from 1 and from 1.1 answer as from 0.9. With y in [0, 1] and z from -1, past
both rims, only the common part refuses. Every volume that builds is within
1e-7 of an integral of the loft's width.

`ResultInvalid` is `NotFinished`, two pcurve findings on one half-edge:
`RowInterval`, and `Certify { ResidualExceeded { MapResidual, sample 0 } }`.
The finish check caught it, so nothing wrong was handed out.

## Two causes

**`ResultInvalid`** is
[a described edge's stale rows on a spline face](../topo/a-description-keeps-a-described-edges-stale-rows-on-a-spline-face.md).
The join describes the kept piece of the rim again as a new chord
(`describe_edges`, `IntersectionDraft::of`), which moves its interval, here
from (1.0, 1.9) to (0, 0.9). The wall's row keeps the old interval, since
`Body::description_remints` leaves a face on a spline chart alone. It refuses
where the kept piece does not start at the rim's first vertex, since only then
does the interval move.

**`EdgeInFace { SplineFace }`** comes from the last arm of
`crates/topo/src/boolean/slit.rs` (`conic_or_line_on`): a line that does not
cross the chart at isolated points is unread on a spline face, and a piece of
the rim lies along the wall's edge.
[The parting's row](../parting/the-parting-reads-no-edge-lying-in-a-torus-or-spline-face.md)
(closed) left that refusal until a point on a chart could be decided. The rim
is a side row of the wall's chart, so its place there is known in advance and
owes no such reading. It refuses where both ends of the piece are inside the
rim, and builds where one is a corner of it.

## Other poses

- A piece in the rim's middle, the bottom rim, and a wall of five stations
  refuse the union, the difference and the common part.
- A rod, a half disc and a disc on a round loft's rim, and a block across a
  round loft, build.

Not run: a block with a cylinder for its side, and an end exactly at a knot of
the wall.

## Read 2026-12-26 (nothing run)

Can the arm that refuses `EdgeInFace { SplineFace }` see that the edge is on a
side of the wall? By reading, no: `conic_or_line_on`
(`crates/topo/src/boolean/slit.rs`) is given the carrier, its span, the surface
and the band, and no edge or record. Its caller `carrier_on_surface` has the
body and the face.

- A certified side reading exists: `pcurves::side_image_of`
  (`crates/topo/src/pcurves/mint.rs`) proposes an image and
  `geom_brep::certify_side_row` decides it.
- For a line it proposes rows and columns over the chart's whole domain only,
  so a piece of the rim gets no image. That is the gap of
  `a-straight-edge-along-part-of-a-loft-walls-side-is-not-handed-to-the-guard`,
  so one change there likely serves both rows; this one also needs the arm to
  ask.
