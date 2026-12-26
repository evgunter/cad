---
id: an-angle-read-over-a-box-that-reaches-zero-length-has-a-tangent-of-zero
kind: issue
title: An angle read over a box that reaches zero length answers the whole turn with a tangent of zero, where its members turn at any rate
status: open
opened: 2026-12-26
priority: P2
cost: C
---

`crates/geom/src/azimuth.rs`, `Azimuth::undirected`: over an enclosure that
reaches zero length, `near`, `beside` and the `principal` reads answer the
whole turn about their reference, built of constants. At a dual over
enclosures its tangent is therefore exactly zero. A member's angle turns at
`(x·y' − y·x')/(x² + y²)`, which has no bound over such a box. So the value is
an enclosure and its tangent is not one.

**Measured** by the review of PR 11465 (2026-12-26), at `Dual<Interval>`:
`y ∈ [−0.044, 1.304]` moving at 1 and `x ∈ [−0.1, 0.1]` moving at 0.5 read a
certified tangent of `[0, 0]`, where the member `(y, x) = (0, 0.05)` turns at
20.

**Who is told.** The `principal` reads leave their cut side undecided over a
box that reaches past the band, so there a leaf is split. Over a box wholly in
band they decide it, zero, and nothing splits; `near` and `beside` decide
outside the log and say nothing at any width. No reader is known to have been
handed such a tangent.

**Cure to weigh**: the tangent that `atan2` itself forms there, a quotient over
an enclosure that holds zero, which no certifying door accepts, under the
window's value. What a scalar's seam offers for that (a value replaced under
a kept tangent, as `SpanLocate::clip_to` narrows one) is the design part.
