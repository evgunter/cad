---
id: a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest
kind: issue
title: a Boolean that cuts a spline wall clear of its collapsed side is refused at rest, since no side is read through a spline chart
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [a-wrapped-loft-needs-walls-whose-rim-is-one-point]
closed: 2026-12-30
pr: 12336
branch: restfront/collapsed-side
---

Found by LOFTMATCH on branch `loftmatch/point-rim`, whose loft walls come
to a point at a corner.

## Measured

A 20 × 10 rectangle at `z = 0` lofted to a circle of radius 4 at `z = 6`
(`sweep::test_support::rectangle_to_circle`), at f64 and ε 1e-9:

- less the box `x ∈ (8, 20)`, `y ∈ (3, 20)`, `z ∈ (−1, 7)`, which takes
  one corner of the rectangle and with it the apex of that corner's wall;
- less the box `x ∈ (5, 20)`, `y ∈ (−20, 20)`, `z ∈ (−1, 7)`, which takes
  two;
- less the slab `z ∈ (2, 3)`, which parts every wall from its point. It
  took about ten minutes in an unoptimised build, and a stack sampled in
  it stood in `topo::spline_region`'s walk of a trimmed wall, reading
  `geom_brep::pcurve_cache::chart_stretch_inf`, which goes to zero at a
  collapsed side. Not compared with a wall that has none.

All three refuse, once for each wall that lost its apex: "whether a collapsed
side of a spline surface lies in a face on that surface cannot be read:
it is off the face's boundary, and no side is read through a spline chart
yet" (`ValidationError::ChartSingularityUndecided`,
`chart_singularity::Undecided::SplineSide`). The same loft less a box
through both caps, clear of every wall, builds.

By the code, a wall beside a pinned corner meets the same arm
(`crates/topo/src/validate.rs`, the arm on `Singularity::Side`). That was
not run.

## What the reading could rest on

On a chart that does not close along the collapsed side, the side runs
from one end of the chart to the other. Near its point the surface is
then a wedge between the chart's two other sides, and a face cannot run
past either. So a face that holds the point holds it on its boundary, and
a point placed off the boundary is outside the face. Only a chart that
closes along the side (a dome's net, whose pole a loop can go round)
needs a side read. Not checked: whether `place_on_boundary` can miss a
boundary that passes the point.

**Met on an egg (SPLINEWALL, 2026-12-26).** Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall: an egg with an unweighted
meridian refuses this at every cut that parts a pole from its wall, level cuts
and slabs included. `the-egg-and-the-elliptic-prism-meet-the-bar` waits on it.

**Met on every loft that ends at a point (LOFTMATCH, 2026-12-29).** Ev approved
such lofts (PR 12194), and cutting the point off one, as to truncate a pyramid,
refuses with this error. Measured on a scratch build at f64, ε 1e-9: a square, a
triangle, a concave L and a circle to a point, cut at `z = 0.5`, keeping the
base. Keeping the point builds, with the right volume.

## Closed

The point is placed by the face's own loops, by the reader that check 6 already
reads a spline face's side with (`topo::spline_trim`, `holds_collapsed_side`).
Every edge must stand more than 3ε from the point. No edge's image on the chart
then reaches the collapsed side, so the loops go round the whole side one number
of times: none is outside the face, and any is inside. What that does not decide
refuses as before, and says whether an image, an edge or the count is at fault.

An image stands within ε of its edge at one parameter. An iso image also runs on
past its edge's end to where it meets the next image, and that run is not
measured (`an-iso-images-meets-are-not-held-clear-of-the-point`). It does not
reach the side either: the meet is within 2ε of the edge's end, so it is off the
point, and an iso line comes to an end of the chart only where it ends itself.

The lead above ("What the reading could rest on") is right, and is what the
count comes to on a chart that does not close along the side. A chart that does
comes to none as well wherever the loops bound a region of it, since the side is
an end of the chart and no loop goes past it. The count is taken and not
assumed, so that a chain read wrong refuses. No body can hold it to more than
that, so what holds it is the unit row `a_point_is_placed_by_the_loops_round_it`.

The two corner cuts, the slab, the egg's cuts and the lofts to a point cut at
`z = 0.5` all build, each with the volume that an independent form gives
(`sweep` `a_wall_cut_clear_of_its_collapsed_side`; the lofts to a point on a
scratch merge with `loftmatch/loft-tip`).

The slab's ten minutes are not this reading's: its own row is
`a-slab-through-walls-that-come-to-a-corner-costs-six-times-one-through-walls-that-do-not`.
