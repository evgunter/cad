---
id: a-corner-two-spline-walls-share-past-a-cut-is-not-handed-to-the-guard
kind: issue
title: A stack of two lofts cut in two refuses the union of its parts, at a corner of the walls that the cut took away
status: closed
opened: 2026-12-29
priority: P0
cost: E
closed: 2026-12-30
---

Found by the lane on the smooth seam between stacked lofts (SECTARMS). P0: a
plain body, cut by a brick and united again.

## What

Two square lofts stand on one another (half-widths 1, 1.2, 1 at z = 0, 0.5, 1
under 1, m, 1 at z = 1, 1.5, 2). Their union builds. A brick cuts it in two
and both parts build. The union of the parts, in both orders at ε 1e-9:

| cut | m = 0.8, smooth | m = 1.2, creased | m = 1.4, creased |
|---|---|---|---|
| upright across the rim, y = 0.1 | `SectorSide`, its own row | refuses | refuses |
| level, 0.001 above the rim | refuses | refuses | refuses |
| level, 0.001 below the rim | refuses | refuses | refuses |

    CurvedPairUnsupported { site: InteriorLoopGuard, kind: Nurbs, other_kind: Nurbs }

Each refusal is `PairTangency::Boundary`. Nothing here is particular to a slab,
or to a seam that is smooth. The upright cut of the smooth stack stops earlier,
at `work/sectarms/two-parts-of-a-smooth-stack-of-lofts-cut-across-its-rim-refuse-to-unite.md`,
and its parts hold such pairs too, so it may meet this guard once that is cured.

## Cause

Traced. The pair refused is a wall of the one loft and the wall round the
corner of the other. Their whole charts share one point, a corner of each, at
the corner of the rim. `shared`
(`crates/topo/src/boolean/spline_known.rs`) hands over a corner only where
each face has a vertex there (`corners`), and the cut took it from one face
or both. The pair shares no side, so nothing at all is handed over, and the
reading, which is over the two whole charts, meets the section at that corner
and refuses.

A side is handed over whole whatever the edges cover (`whole_side`). A corner
is not.

## Fix

Ask the corners as the sides are asked: the four corners of the one chart
against the four of the other, whether or not a face has a vertex there. As
a trial, each such pair proved one point to within the band's zero was handed
over as well as those read today. Every refusal of the guard in the table
then went away, and each union built with 10 faces, as the uncut stack has. The
trial did not check volumes, other ε, or the rest of the suite. The comment
on `PairCorner` (`crates/geom-brep/src/ssi/pair.rs`) says that the caller has
a vertex there, and would change with it.

`work/sectarms/a-spline-pair-refuses-where-a-shared-side-is-an-edge-of-neither-face.md`
is the neighbour of this row: there the walls share part of a side.

## Done when

The parts of each stack in the table that the guard refuses unite to the
whole's volume, in both orders at the three ε, with rows.

## 2026-12-30: closed

Each pair of chart corners proved one point is handed over, whether or not a
face has a vertex there (`cut_corners`,
`crates/topo/src/boolean/spline_known.rs`), and one that the reading cannot
read is as one not handed in. The parts of each stack that the guard refused
unite to the whole's volume, in both orders at the three ε.

Since the table above was made, two walls that are shown to stand apart are
cleared before their section is read (`2b515c3a10d`). That is enough for the
upright cuts of both creased stacks, and for the level ones at m = 0.8 and
1.2; at m = 1.4 the level ones were not tried without the corner. A
**leaning** cut through the rim is what still needed it: with the corner not
handed over, the parts of the creased stacks cut so refuse as the table says.
The rows are in `crates/sweep/tests/straight_lofts_stacked_on_a_shared_rim.rs`.
