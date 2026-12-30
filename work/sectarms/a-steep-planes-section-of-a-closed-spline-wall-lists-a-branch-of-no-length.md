---
id: a-steep-planes-section-of-a-closed-spline-wall-lists-a-branch-of-no-length
kind: issue
title: A plane's cut that goes once round a closed spline wall refuses as a branch of no length where its march takes one step
status: open
opened: 2026-12-26
priority: P1
cost: M
---

A level cut of a rounded square tube refuses, and so does every brick cut into
its side:

`GermSectionUnbuilt { why: Refused(Unaccounted { cause: "ssi: a branch 0e0 m
long is too short at this tolerance to halve its gaps to the fit's samples" }) }`.

The solid is `topo::test_support::barrel_solid(&wall, cuts, tol)`: one spline wall closed in `u`,
held as two faces. `straight_barrel()` is a rounded sixteen-gon of radius 1;
"the square" is a rounded square 2 m across, the same knots with the control points
(1, 0), (1, ±0.25), (1, ±0.75), (±0.75, 1), … on its sides, z = 0 to 1 (a probe's net, in no fixture).

| Wall | Partner | ε |
| --- | --- | --- |
| the square, parted at 0 and 0.5 or 0.05 and 0.95 | the level half space at z = 0.4; a slab; a brick's level faces; the half space tilted 1.2 rad about x | 1e-9, 1.37e-12, and the level one at 1e-6 |
| `straight_barrel()` parted at 0.2 and 0.7 | the half space through (0, 0, 0.5) with normal `(sin 1.2 · cos a, sin 1.2 · sin a, cos 1.2)`, `a` 80° and 260° | 1e-6; it builds at the other two |
| the same | half spaces through (1, 0, h) with normal (0, 1, a), h 0.5 and 0.52: `a` 0.001 and 0.005 | each |
| the same | the same, `a` 0.01 and 0.02 | 1e-6, 1e-9; at 1.37e-12 `Carry(PadsMeet { stop: Work })`, pads about 1e-9, not traced |

At 90° and 270° the steep plane builds now.

## Cause

Traced by printing the march's states in six of these poses, one of each kind.
The branch is the whole ring, from the seam round to the seam, and the march
gives it two samples: `(u, v)` = (0, h) and (1, h). The wall is closed, so they
are one point of space. `fit_minimum` (`crates/geom-brep/src/ssi/refine.rs`)
then has to add samples, and measures a gap by the distance between its two
ends in space. That is 0, so the half of the gap is in the band, and it
refuses the branch as too short. The ring is about 6 m long.

So a gap is measured by a chord that a closed wall can make nothing of. A
length read along the branch would tell the ring from a point, and the midpoint
in the chart, `u` = 1/2, is on the section or near it. Why the march is content
with one step here, and takes many on the round wall's level cut, is not read.

A brick that leans 1.3 rad across the seam of `straight_barrel()` cut at 0.05
and 0.55 was reported here at ε 1e-6 by PR 12075's lane and has not been run
since.

Done when these poses build, each with its volume against a second path.
