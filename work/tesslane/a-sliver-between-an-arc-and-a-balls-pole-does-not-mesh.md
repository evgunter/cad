---
id: a-sliver-between-an-arc-and-a-balls-pole-does-not-mesh
kind: issue
title: a ball whose pole lies 1e-8 off its section arc builds, and its mesh refuses UnresolvedWinding on a triangle 4e-8 wide beside the pole
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart` (2026-12-24), once these poses
built.

A post of radius 1 and height 2 about `y`, and a ball of radius 0.2 centred
on its wall at `(1, 0, 0)`, its pole tilted from the ruling toward the
wall's normal. The section arc then runs past the pole at `0.2` of the tilt.
At ε 1e-9, δ 1e-2 (`topo::intersect(&ball, &post)` and
`topo::subtract(&ball, &post)`):

| tilt | the arc from the pole | ball ∩ post | ball ∖ post |
|---|---|---|---|
| 55 and 60 ε | 1.1e-8, 1.2e-8 | `UnresolvedWinding` | `UnresolvedWinding` |
| 70 to 130 ε | 1.4e-8 to 2.6e-8 | `UnresolvedWinding` | meshes |
| 160 ε and up | 3.2e-8 | meshes | meshes |

The bodies pass tier 3 and their volumes are right. At 60 ε the triangle in
ball ∩ post is of three points at one place along the wall's ruling and
`3.7e-8`, `2.8e-8` and `-3.7e-8` along `z`, of height `1.5e-15` against an
allowance of `1.8e-15`. Which face it is on, and which reader sets three
points so close, are not looked into.

With the post first these tilts refuse before a mesh, at the azimuth's
period gate
(`work/sectarms/an-arc-running-close-by-a-balls-pole-refuses-its-azimuth-period.md`).
At 1e-6 tilts of 51 to 1000 ε all mesh.

At 1.37e-12 a tilt of 300 ε to the other side (4.1e-10, the arc 8.2e-11
from the pole) builds in three of the six operations and orders, and none
of the three meshes.

Near kin: [[a-cap-whose-pole-is-a-micron-inside-its-rim-chords-the-rim-too-finely-to-wind]].

## Done when

The table's bodies mesh, held by a row.
