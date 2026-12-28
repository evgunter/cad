---
id: a-spline-pair-refuses-where-a-shared-side-is-an-edge-of-neither-face
kind: issue
title: A spline pair refuses where part of a shared side is an edge of neither face
status: open
opened: 2026-12-24
priority: P1
---

Two spline walls that share a side of their charts read clear where the
edges of the two faces cover that side between them
(`crates/topo/src/boolean/spline_known.rs`, `shared`). Where they cover
only part of it, the pair refuses `PairTangency::Boundary`: the pair's reading
is over the two whole charts, and the rest of the side is part of the
section there, though neither face reaches it.

## Seen

A straight barrel loft (`crates/sweep/tests/walls_that_share_a_side.rs`,
`barrel(0.0)`) cut at `z = 0.3` and `z = 0.6`: the lower two of the three
pieces, walls of one against the neighbouring walls of the other, with the
cut walls taken as one carrier. The seam above `z = 0.6` is an edge of
neither, and all 8 neighbouring pairs refuse `Tangent(PairTangency::Boundary)`,
at ε 1e-9. The guard stops the union of any two pieces of a loft that was
cut into three.

It is P1 and not P0 because no union reaches it yet: the pieces' cut walls
have first to be decided one carrier.

A square loft slid along its side on another refuses for another reason, and
has a row of its own
(`work/sectarms/a-straight-edge-along-part-of-a-loft-walls-side-is-not-handed-to-the-guard.md`).

## Fix

Ask over the two faces' own part of each chart, which is what the guard's
rule asks about (`crates/geom-brep/README.md`, *interior-loop guard*): read
the pair over a window of each chart that holds the face, its sides taken as
the ends of the rectangle. What is past the window is set aside as the
part of a wall past an implicit face's end is
(`crates/geom-brep/src/pair_section/spline_implicit/faces.rs`).

## What the topology would hand over

- **Each face's window**: the chart rectangle that holds the face, from the
  boxes of its boundary edges' images in the wall's chart
  (`crate::pcurves`), rounded outwards.
- **The shared rows cut to the window.** `shared` hands over every row that
  an edge of either face runs. Along a shared side, those cover the part
  that lies in either window, so the rest is outside both.
- **What stands at each side of a window**: a side of the chart, or a cut
  inside it. Only a side of the chart can hold a row that both charts
  share, and at a cut the section leaves the window and ends there.
- **The corners of the seam at a cut**, where the two windows end along the
  shared side: they are the ends of the last edge there, and are corners of
  neither chart.
