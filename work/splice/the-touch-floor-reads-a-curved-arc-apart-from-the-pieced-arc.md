---
id: the-touch-floor-reads-a-curved-arc-apart-from-the-pieced-arc
kind: issue
title: arc_distance_floor's ArcPieces reads an ellipse, spiric or spline arc at the carrier's whole speed bound, beside PiecedArc's per-piece reading of a spiric's or spline's arc
status: open
opened: 2026-10-26
priority: P2
cost: M
---

Found in the second review of PR 5715 (branch `splice/touch-doors`).

There are two piece readings of "is this point clear of this curved
arc":
- `splitting::containment::ArcPieces` (the floor of
  `arc_distance_floor`, which the touch gate and the cell door read)
  walks the arc on `geom::Curve3::point_walk`. Each piece is a ball
  of `speed_range`'s sup times its half-width: a spiric's sup over a
  whole period, a spline's over its whole control net.
- `splitting::pieced_arc::PiecedArc` (the in-plane walk's boundary
  reading, behind `spiric_arc` and `spline_arc`) bounds each piece
  over its own window: a spiric's `spiric_rate_bounds` over the
  piece's `ρ` and `|sin v|`, a spline's Bézier piece off the blossom.
  Near a spiric's fold that is up to 10⁴ times tighter.

`ArcPieces` is sound but coarser, so a ball near a fold or a long
spline clears later than it could, or not within the budget. Putting
`ArcPieces` on `PiecedArc`'s pieces would give one reading. It moves
certified decisions, so it was not done in that PR's review pass.
`PiecedArc` landed on main during that review. Its reading answers
"on or off within the band", where the floor needs "clear past a
radius", so the fold needs the piece balls shared, not the whole
reading.


Moved from SPLICE to SPLICECARRIER on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICECARRIER to SPLICE on 2026-11-02, by `git mv`, when SPLICECARRIER merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

**An ellipse walks too (2026-12-03, PR 8075, `embedcorner/past-corner`).**
`arc_distance_floor` now walks `ArcPieces` after every cover whose
nearest distance is a bound, not the arc's own
(`geom_brep::extent::cover_is_exact`): an ellipse arc as well as a
spiric's and a spline's. An ellipse's speed bound is its larger
semi-axis `a` over the whole arc. Its speed `|c′|` is `a` at the ends of
its minor axis and `b` at the ends of its major axis, so there a
piece's ball is up to `a/b` wider than the arc's own speed gives: the
same coarseness, at a ratio of the ellipse's axes rather than a fold's.
`PiecedArc` has no ellipse reading, so the fold here would bring one.
