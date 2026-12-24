---
id: a-wall-ruled-to-one-point-meshes-far-finer-than-its-certificate-needs
kind: issue
title: a spline wall ruled to one point is sampled at the general net's bound, so a flat triangle meshes to thousands
status: open
opened: 2026-12-24
priority: P1
cost: M
---


Found by LOFTMATCH building walls that come to a corner (PR 10577).

## The finding

A spline wall ruled from a curve to one point triangulates in the cone's
development and is certified by `NurbsCellGrid::cert_about`, which knows
that such a wall is straight along every ruling. Its lattice still comes
from the general net's bound, which does not.

Triangles in each face of a 20 x 10 rectangle lofted to a centred circle
of radius 4 at height 6 (four flat triangles, four quarter cones, two
caps), sorted, on `loftmatch/point-rim`:

| delta | the two caps | the eight walls |
| --- | --- | --- |
| 1e-1 | 114, 238 | 819, 819, 1591, 1591, 2818 x 4 |
| 1e-2 | 360, 754 | 8000, 8000, 11903 x 4, 16029, 16029 |
| 1e-3 | 1142, 2382 | 80194, 80194, 86732 x 4, 160210, 160210 |

A flat triangle needs one triangle at any delta, and a quarter cone of
rim radius 4 needs the chords of its rim: 11 at 1e-2. The boundary's own
chords are finer than that where the neighbouring face asks for it.

## What would settle it

The lattice step of such a face sized from what `cert_about` charges:
nothing along a ruling, and across it only the rim's curvature. The walls
are right as they are, and only cost more than they need.

## Why P1

`crates/mesh/README.md` `[mesh.sizing]` asks for the coarsest step the
certificate grants, and a gap that a design page discloses is at least P1
unless its effect is measured and small. This one is measured and large:
the first duct a document can now loft from a rectangle to a circle is
over 800 000 triangles at a delta of 1e-3, on flat triangles and cones.
