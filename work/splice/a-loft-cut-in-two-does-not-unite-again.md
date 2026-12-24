---
id: a-loft-cut-in-two-does-not-unite-again
kind: issue
title: A loft cut by a plane refuses the union of its two halves
status: open
opened: 2026-12-24
priority: P0
cost: M
refs: [the-carrier-ladder-cannot-read-a-spline-carrier-so-coincident-spline-faces-never-merge]
---

## What

A lofted solid is cut by a plane into A ∖ H and A ∩ H, which both build.
Their union refuses, on every loft and each cut tried:
`SplineCrossingUnsettled { why: Floor }`.

| cut | ε | refuses |
|---|---|---|
| z > 0.6 | 1e-6 | 3 of 3 lofts |
| z > 0.6 | 1e-9 | the square barrel (others not run) |
| y > 0.13 | 1e-6 | 3 of 3 |
| notch | 1e-6 | 3 of 3 |
| notch | 1e-9 | the square barrel (others not run) |

The lofts: a square barrel (sections of half-width √2·1.0, 1.3, 1.0 at
z 0, 0.5, 1, degree 2, volume 5.792), a round barrel (circles of radius
1, 1.3, 1, volume 4.5490546790), and a twisted prism (a square and its
copy turned 0.4 rad, degree 1, volume 3.8947479920). At ε 1e-6 three
lofts of other sizes refuse alike in both operand orders.

## Why

Cutting a wall keeps the wall's whole surface on each half. The union
then stops in turn at four readings, each of which hid the next:

1. **An edge against the partner's untrimmed wall.** An edge of one half
   that bounds the wall, a cap rim or a corner seam, lies along the other
   half's chart and outside its trim. The boundary pass reads it clear,
   and `topo::boolean::reduce::spline_interior` walks it against the whole
   chart, where a curve lying in the surface leaves no box clear and
   proves no crossing: the walk's floor.
2. **The cut edge against its copy.** The two halves hold it on one fitted
   net, each running its own way, and `geom_brep::curve_pair::meet` read
   two copies of one net only where both run alike.
3. **The cut edge in the partner's cap.** A spline lying in a plane had no
   reading that says so: `geom_brep::curve_face::pose` sent every spline
   span to its composite, which refuses as a tangency.
4. **The two walls at the cut's corners.** They are one surface, so no
   order of contact parts them, and the sector reading refuses
   (`BooleanDecision::ConicBend`). An analytic wall is decided one
   carrier with its copy at the glue door, which also spares it 1; the
   ladder has no reading of a spline carrier.

2 and 3 are answered. 1 and 4 wait on whether the ladder may decide two
spline surfaces one: the row in `refs`.

## Done when

The three lofts, cut by each of these at ε 1e-6, 1e-9 and 1e-12, unite to
the loft's volume and area, with a closed mesh.
