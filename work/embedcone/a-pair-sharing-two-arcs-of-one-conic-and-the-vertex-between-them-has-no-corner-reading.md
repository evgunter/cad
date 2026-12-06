---
id: a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading
kind: issue
title: A wall and a cap that share two arcs of one conic and the vertex between them refuse at depth 0: corner_of names no corner where both of the vertex's edges are on the shared cell
status: open
opened: 2026-11-30
priority: P1
cost: H
---



## Finding

From `embed/cone-image` (2026-11-30), traced on the landing branch at
`c4b7aaf991` with that unit merged in; the exit is in code that unit
does not change.

**The body.** A frustum revolved a full turn (one band wall, LATHE)
and split by a tilted plane that runs out through the top cap, the side
below: `CAP_CUT` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`((0.7, 0.31, 0.9), (0.86, 0.3, 0.7), false)`, and the same shape with
the tilt toward a ruling, `(0.86, 0.3, 0.0)`. The section through the
wall is cut in two by the wall's wrap edge, so the cone wall and the
cut cap share BOTH arcs of the section and the vertex where they meet.

**The pair and the exit.** `topo::clearance::embedded` refuses
`Uncertified { Departure }` on the cone wall against the cut cap across
one of the arcs, at depth 0, at `f64` and at `Interval`, in every
placement (as built, turned, a hundred out, mirrored). Both faces are
`Structural`, both at `beside_curve`'s unread corner
(`crates/topo/src/injective.rs`), at that one vertex: its two walls are
the two arcs, both on the shared cell, and `corner_of` answers `None`,
since it names a corner by a wall read on the shared cell and another
that leaves it. `reading` is never asked. So neither the one-conic
admission (`one_stated_conic`) nor any chart's curve reading decides
it: with the tilt toward a ruling the two arcs are stated a half turn
apart, one the other restated, and the pair refuses all the same.

**It is a corner kind with no reading on any chart.** For two straight
sides the presentation has `Zero::Corner`; for two arcs of one conic
through a shared vertex there is nothing. A cylinder cut out through a
cap by the same split has the same pair.

**Band P1**: a valid body a kernel verb builds every day (a cone or a
cylinder cut obliquely through a cap) that the certificate refuses, and
a special case of "two shared sides meeting at a shared vertex" that
the straight sides already have a reading for.

## What a fix needs

An argument, on both charts of the pair:
- on the plane cap, the two arcs as one run of one conic through the
  vertex (the conic's own presentation, `plane_conic`, continued across
  the vertex), where the two are one stated conic; where they are two
  statements a rounding apart
  (`work/conic/a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart.md`)
  that reading is not available and the corner needs another;
- on the cone or cylinder wall, the two arcs as one chart curve through
  the vertex, with the wrap edge ending there on the face's far side:
  three edges at one vertex of the face, which no corner reading takes.
  On a cone it also needs the section arc read as a curve at all, which
  no reading does
  (`work/embedcone/a-cones-section-arc-is-presented-as-a-curve-by-no-reading.md`);
  the cap cut would be that reading's first verdict-bearing body.

## Rows it turns over

`self_intersection_proves_injectivity::a_split_cone_refuses_on_a_pair_holding_its_wall`
(the cap cut, both scalars, every placement),
and any body through a cap cut's wall, whose crossing is not reached
because the body refuses here first.

## Note (2026-12-03, `embedchart/chart-image`, PR 8050)

The certificate's `plane_conic` is deleted by that PR: a plane's chart
curve is the image `geom_brep::chart_pcurve_over` derives
(`injective::plane_curve`), a harmonic row for a conic. The reading
named above would continue that row across the vertex. The claim is
unchanged.

## Since `embedchart/both-shared` (2026-12-03)

`corner_of` names the corner (`Corner::both`) and `reading_in` reads it at a
straight angle, as one conic or as one run on a chart with no periodic
axis. The cap's side is now read; the cone wall's is not (its section arcs
are `focalsection` rows, which `reads_curve` reads as no curve, and its chart
is periodic), so the wall stays `Structural` at the vertex and the pair
still refuses `Uncertified { Departure }`: at once, by `unsigned_against`,
which holds the cap stuck against the stuck wall where its corner has no
one-conic reading. Not closed by that unit: the wall's reading is this
row's and EMBEDCHART's
`a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run`.
