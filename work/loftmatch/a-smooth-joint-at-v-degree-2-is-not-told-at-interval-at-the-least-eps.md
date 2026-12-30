---
id: a-smooth-joint-at-v-degree-2-is-not-told-at-interval-at-the-least-eps
kind: issue
title: At Interval and the least ε, a loft of circles at v-degree 2 refuses, since the box about its smooth joint's lean is wider than the band
status: open
opened: 2026-12-30
priority: P4
cost: M
---


Two circles of two arcs each and then a point off their axis, at v-degree 2, build
at `f64` at every ε, and at `Interval` at 1e-9 and 1e-6. At `Interval` and
ε = 1.37e-12 the loft refuses `TurnUndecided` between sections 1 and 2.

The walls of one circle's two arcs meet smoothly, so the sine between them is zero
along the whole joint. Its coefficients (degree 11) come out in boxes of ±5.8e-13
over the stretch from 5/8 to 3/4 of the wall, where the wall is a metre wide. The
lean there is so bounded by 3.7e-12, past the band, on either side. Halving narrows no
box, so `told` (`crates/geom-brep/src/contact/change.rs`) can't say that the
crease does not turn. The stretch is far from the point, so a loft of three circles
should meet it too. That was not tried.

What would close it: a sine whose boxes are narrower there, by a form with fewer
products, or the smooth joint read as an identity, as a contact's is.

The least-ε case is allowed to refuse in
`crates/sweep/tests/a_loft_ends_at_a_point.rs`, `a_loft_to_a_point_at_every_scalar`:
take that arm out with this row.
