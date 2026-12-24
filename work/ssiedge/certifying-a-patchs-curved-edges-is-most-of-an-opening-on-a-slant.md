---
id: certifying-a-patchs-curved-edges-is-most-of-an-opening-on-a-slant
kind: issue
title: Opening a rounded drafted cup takes seconds, nearly all of it in certifying the curved edges of the four patches at its corners
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-wall-does-not-end-square-at-an-opening]
---

## Finding

Where a slanted plane cuts a cylinder, the wall of an opened shell ends on a
rational patch (`crates/topo/src/square_end.rs`). The patch has two curved
edges, each on a side of its own domain: one with the wall's face and one with
the inner cylinder. Each is described as the pair's intersection and
certified by `geom_brep::ssi::certify` with a fitted image on the patch.

A 60 × 40 × 30 mm cup, drafted by 5 degrees, its corners rounded at 4 mm,
opened at `t` = 2 mm. Release build:

| | widens to its mouth | narrows to it |
|---|---|---|
| the shell | 4.0 to 4.5 s | 4.6 s |
| the shell of the same cup with sharp corners | 0.06 s | 0.08 s |
| union with a block across a flat end | 1.2 to 1.3 s | 1.2 to 1.4 s |
| the same, its rim cut flat first | 0.02 s | 0.02 to 0.03 s |
| union with a block across a rounded corner | 0.9 to 1.0 s | 0.9 to 1.1 s |
| the same, its rim cut flat first | 0.03 s | 0.02 to 0.03 s |

The unions are the operation alone. Finishing the result again, measuring it
and meshing it take each to between 2 and 3.2 s. Two runs, beside a build.

In a debug build `certify_branch` runs 16 times for the cup, 0.6 to 0.75 s
each, on images of 33 to 37 control points. Most of the rest is in fitting
those images (`edge_nurbs::chart_image`). A stack sampled during the run is in
one of the two at nearly every sample.

- The patch's degree is most of what can be saved on this side. One piece of
  degree 5 round a whole turn costs four to six times as much as four pieces
  of degree 3. An arc under a third of a turn is one piece of degree 2.
- Knots added to the patch do not help the cup, and cost a little.

## What may help

The edge runs along a side of the patch's domain, so its image is that side,
and only the parameter along it has to be fitted. The one-arc proof reads each
box's stretch of the side as a side
(`crates/geom-brep/src/ssi/one_arc.rs`, *The side arm*). An edge that is
declared to be the patch's side could be certified there once, by its
distance from the other surface along the whole side.

## Done when

The cup opens in a time comparable with the same cup with sharp corners,
or the reason that it cannot is written here.
