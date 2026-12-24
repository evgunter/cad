---
id: a-collapsed-sides-foot-reads-a-rounding-quotient-along-it
kind: issue
title: A foot on a wall's collapsed side is refused: the residual along the side is a rounding quotient
status: open
opened: 2026-12-24
priority: P1
---

Found by the seam lane of SECTARMS on PR 10397 (2026-12-24). It is main's
too: the first Newton run, which that PR leaves alone, returns the residual.

The nearest point of a cone's tip to a point beyond it is the tip, a whole
side of the net's rectangle. The partial along that side is exactly zero in
the net. `NurbsSurface::project_from_seed`
(`crates/geom/src/surfaces/projection.rs`) forms it on the net translated to
the query point, where the weighted average of equal points rounds, so the
partial is some `1e-20` and not zero. `along` divides by its length unless
that is exactly zero, and reads `d·r/|d|`, a rounding direction dotted with
the distance: anything up to the distance itself.

Driven on the cone `r + z = 1` as a rational net, at `f64`: a point
4.681e-6 m off, whose foot is the apex at that distance exactly, reads
`along: [Free(-4.46e-6), Edge(-3.08e-6)]` at `u = 0.2497, v = 1`. `foot`
(`geom_brep::stopped_foot`) wants the free residual zero at the band, so it
refuses a true foot. Six of the first hundred random points off the apex,
1e-13 m to 1 m, read so by more than 1e-9.

The refusal is typed, so it is no wrong body, but a point whose foot is a tip
or a pole is ordinary: a ball or a corner near one. No public boolean has been
driven to it. `NurbsSurface::nearest_from` returns the right place there; what
is wrong is the residual beside it.

Read beside it: `a-closed-collapsed-side-has-no-turn-or-side-reading`
(charttail), which wants the side read once such a foot stands.

## Done when

A coordinate the surface does not move in is not read as free: `along` says so
from the net (the side's control points are one point), or the partial is
formed where it is exactly zero. Rows at a cone's tip and a sphere's pole, at
`f64` and `Interval`, red when the quotient is read.
