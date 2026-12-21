---
id: net2-rate-box-over-a-one-ulp-stretch-is-wider-than-over-its-superset
kind: issue
title: net2_rate_box over a one-ulp parameter stretch reads its difference quotient, wider than its rate over any superset
status: open
opened: 2026-12-20
priority: P3
cost: M
refs: [a-run-starting-at-a-join-narrows-a-ulp-short-of-it-and-its-curved-t-takes-a-sliver-of-the-lap-before]
---


## Finding (EMBED, PR 9647, 2026-12-20)

`crates/geom-brep/src/pcurve_cache/rate.rs` `net2_rate_box` reads a
span one ulp wide "as wide as its difference quotient makes it" (its
own comment), so its box over such a stretch is wider than over any
superset of it. Measured on the sphere/torus ring's closed spline
section 10v1 (`germ_sphere_torus_placements`' ring), span
`(−1.5168784302420324, −0.5168784302420323)`: over the one-ulp stretch
at the span's end the `u` rate read `[−10.9, 19.9]`, against
`[4.5077, 4.6238]` over the next piece. A point (`a == b`) reads its
point rate and is tight.

Two callers made such stretches, both in
`crates/topo/src/injective.rs`:
- `Pieces` carried a closed row's lap as a float offset, so a member a
  lap on re-entered the lap before by an ulp. PR 9647 retires that
  (`Lap`, `ChartCurve::lapped`). The ring's cells at the join were
  `Local` at every depth because of it.
- `narrowed` can end a run's parameters one ulp short of a join, so a
  rate over the result takes such a stretch. Filed on EMBED as
  `a-run-starting-at-a-join-narrows-a-ulp-short-of-it-and-its-curved-t-takes-a-sliver-of-the-lap-before`.
  No reader takes that rate today.

No verdict rests on it now (P3). The repair at the root: a stretch the
net door cannot read tightly is read no wider than a superset it can
(for instance the hull of its two end points' one-sided rates and the
enclosing knot span's box), so a caller's rounding cannot widen a rate.
