---
id: a-block-whose-face-holds-part-of-a-lofts-end-rim-refuses
kind: issue
title: A block whose side holds part of a loft's end rim, and ends partway along it, refuses the union and the difference
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P0
cost: M
---

A normal pair on round numbers. The loft has square sections of half-width
1, 1.4, 1 at z = 0, 1, 2, degree 2 (volume 12.949333). The block bites into
the side x > 0 and rises past the loft's top, z in [0.9, 3], x up to 3. The
loft's top rim runs along x = 1. The table is at eps 1e-9; the unions and the
common parts answer alike at 1e-6 and 1e-12.

| Block | Union, loft less block | Block less loft | Common part |
| --- | --- | --- | --- |
| x from 1, y in [0, 0.9] | `EdgeInFace { SplineFace }` | builds, 3.504120 | builds, 0.275880 |
| x from 1, y in [0, 1] | `EdgeInFace { SplineFace }` | builds, 3.893467 | builds, 0.306533 |
| x from 1, y in [-1, 1] | `EdgeInFace { SplineFace }` | builds, 7.786933 | builds, 0.613067 |
| x from 1, y in [-2, 2], holding the whole rim | builds | builds | builds, 0.815520 |
| x from 1, y in [0, 1], z up to 1.9 | builds | builds | builds, 0.302667 |
| x from 0.9, y in [0, 1] | builds | builds | builds, 0.416533 |

With y in [0, 1] and z from -1, past both rims, all four build (common part
0.533333). z from 1 and from 1.1 answered as from
0.9 before, and were not run again. Every volume that builds is within 1e-5 of
an integral of the loft's width.

## The cause

The common part refused `ResultInvalid` where the kept piece of the rim did not
start at the rim's first vertex:
[a described edge's stale rows](../topo/a-description-keeps-a-described-edges-stale-rows-on-a-spline-face.md)
(closed). What refused after that has the other cause.

**`EdgeInFace { SplineFace }`** comes from the last arm of
`crates/topo/src/boolean/slit.rs` (`conic_or_line_on`): a line that does not
cross the chart at isolated points is unread on a spline face, and a piece of
the rim lies along the wall's edge.
[The parting's row](../parting/the-parting-reads-no-edge-lying-in-a-torus-or-spline-face.md)
(closed) left that refusal until a point on a chart could be decided. The rim
is a side row of the wall's chart, so its place there is known in advance and
owes no such reading. It refuses where the block's side ends on the rim at both
ends, a corner of the rim included, and builds where the block runs past a
corner.

## Other poses

- A piece in the rim's middle (y in [-0.5, 0.5]) and the bottom rim (y in
  [0, 0.9], z in [-1, 1.1]) refuse the union and the difference. Their common
  parts build, 0.306533 and 0.275880.
- A wall of five stations refused all three before the described edge's rows
  were kept current; not run since.
- A rod, a half disc and a disc on a round loft's rim, and a block across a
  round loft, build.

Not run: a block with a cylinder for its side, and an end exactly at a knot of
the wall.

## Closed

Every refusal in the table builds, at the volume that the loft's half-width
integrates to: `crates/sweep/tests/a_block_whose_side_holds_part_of_a_lofts_rim.rs`.

- **The parting** reads a chart that meets the edge's carrier along one end of
  the chart alone (`chart_beside`, `slit.rs`). A plane holds the carrier and has
  every control point off that end on one side of it. A loft's section plane is
  one for its end rims. The end is the edge of the chart's domain, so the carrier
  lies inside no face on the chart, whatever its trim.
- **The stale rows** are TOPO's row, linked above: the doors that describe an
  edge drop them, and the finish completes them.

A line along the wall inside its chart still refuses.
