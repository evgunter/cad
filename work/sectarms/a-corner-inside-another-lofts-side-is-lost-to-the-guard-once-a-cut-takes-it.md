---
id: a-corner-inside-another-lofts-side-is-lost-to-the-guard-once-a-cut-takes-it
kind: issue
title: A loft that stands by its corners inside another's sides, cut across the rim, refuses the union of its two parts
status: open
opened: 2026-12-30
priority: P0
cost: M
---

Found by the lane on `work/sectarms/a-corner-two-spline-walls-share-past-a-cut-is-not-handed-to-the-guard.md`
(SECTARMS), as its neighbour. P0: a plain body, cut in two and united again.

## What

A square loft of half-widths 1, 1.2, 1 at z = 0, 0.5, 1 carries one of
half-widths r, m·r, r at z = 1, 1.5, 2, with r = 1/√2, turned by 45° about the
axis. So the upper foot's four corners stand at the middles of the lower rim's
four sides. The union builds with 14 faces. The whole is cut in two, both parts
build, and they are united, in both orders, at each of ε 1e-6, 1e-9 and
1.37e-12 alike:

| cut | m = 0.8 | m = 1.2 |
|---|---|---|
| level, 0.001 above the rim or below it | unites | unites |
| upright, y = 0.1 | unites | refuses |
| a plane through (0, 0, 1) with normal (0, 0.3, 1) | refuses | refuses |

Each union that builds has 14 faces and the whole's volume to 3e-15. Each
refusal is

    CurvedPairUnsupported { site: InteriorLoopGuard, kind: Nurbs, other_kind: Nurbs }

## Cause

Not traced. The likely one is the closed row's, for a corner of one wall alone:
a corner that stands on a side of the other wall is handed to the pair's
reading only where the operation settled a vertex there on an edge
(`landed`, `crates/topo/src/boolean/spline_known.rs`). A cut takes the vertex
from one part, or the edge from the other, and the reading, which is over the
two whole charts, still meets the section at that corner.

If so, the cure is the closed row's too: ask each chart corner of the one wall
against the four whole sides of the other, wherever it is proved on one, and
leave one that does not read to the walk.

## Done when

The refusal is traced, and the parts in the table unite to the whole's volume,
in both orders at the three ε, with rows.
