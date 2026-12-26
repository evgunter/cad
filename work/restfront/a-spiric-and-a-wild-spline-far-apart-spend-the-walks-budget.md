---
id: a-spiric-and-a-wild-spline-far-apart-spend-the-walks-budget
kind: issue
title: A spiric and a spline of very uneven weights refuse as Exhausted though metres apart
status: open
opened: 2026-12-26
priority: P3
---

Found by the review of PR 11567. `geom_brep::curve_pair::meet` refuses
`Unsettled(Exhausted)`, and `apart_past_ends` does not show the two apart, on
18 of 3,000 random pairs that stand 0.13 to 3.1 m from each other, at each of
ε 1e-9, 1e-6 and 1.37e-12. All 18 are a spiric against a spline. A second seed
gave 17: 13 of those, and 4 of a spline against an ellipse or a periodic cubic.

The splines have degree up to 9, weights from 1e-3 to 1e3 and clustered knots.
Of 2,309 pairs with everyday splines (weights within half a decade of 1, even
knots, up to 12 spans), 437 of them against spirics, none refused. No body was
built with such a pair; check 9 would refuse it `RingContactUnread`.

**What would close it:** a pair metres apart is shown apart whatever the
spline's weights are, by the boxes of its control nets against the spiric's.
