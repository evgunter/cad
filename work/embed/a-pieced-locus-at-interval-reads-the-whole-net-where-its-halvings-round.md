---
id: a-pieced-locus-at-interval-reads-the-whole-net-where-its-halvings-round
kind: issue
title: a pieced locus at Interval reads the whole net wherever its span's halvings round
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision]
---


`geom_brep::extent`'s pieced locus cuts its span with `span_cuts`,
which halves it six times with `geom::mid_param` in the scalar. At
`Interval` a middle that rounds is a box, every halving after it
inherits the box, and a piece whose end is not a point has no cover of
its own (`spline_pieces` refuses a window whose end is not a point), so
the whole carrier's net is read in its place. A station inside that
net's hull then reads nothing.

Measured by PR 8395's review (probe B, branch
`embed/spline-locus-review-c3b779`, `crates/geom-brep/src/extent/review_probe.rs`):
the same planar cubic on four domains, a station in its plane 0.12 off
the curve toward its chord (sampled distance 0.1199):

- on `(0, 1)` and `(-3.7, 3.55)`: `f64` 0.119768, `Interval` 0.119768;
- on `(0.1, 0.7)` and `(1/3, 5/7)`: 64 of 64 pieces end off a point;
  `f64` 0.119768, `Interval` [0, 0].

Over 400 random clamped splines (probe A), 247 domains have such a
piece. The reading is still a bound from below, so it is conservative
(a valid body can refuse; none is certified on it), and the reading
over the edge's own span before `embed/spline-locus` had the same
hole. A periodic loop is read over its base turn, whose ends are held
points; its halvings stay points only while they do not round.

`geom::cover::readings`' `spline_pieces` already enters each interior
cut "computed from the window's ends and entered as the constant it
is", so one cutter of a window keeps its cuts points and the other
does not.

Class: other halving loops in the scalar that feed `ParamWindow`.

A periodic loop off the unit turn still falls into it. A loop's
locus is its base turn, whose ends are held points, but the turn's
halvings round like any other span's. Measured by the delta check of
PR 8395's review: loops built through `PeriodicNurbs3::new` with
(base, period) = (0.1, 0.7) and (5, 1/3), in both senses, cut into 64
of 64 pieces with an end off a point, and a station reads `Interval`
[0, 0] where `f64` reads 0.138343. `PeriodicNurbs3::interpolate`
always yields base 0 and period 1, so only a loop built through `new`
reaches this. Conservative, as above.
