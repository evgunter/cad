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

**By reading, not measured.** No reader is known to have been handed it: the
`principal` reads leave their cut side undecided there, so a leaf is split, but
`near` and `beside` decide outside the log and say nothing.

**Cure to weigh**: the tangent that `atan2` itself forms there, a quotient over
an enclosure that holds zero, which no certifying door accepts, under the
window's value. What a scalar's seam offers for that (a value replaced under
a kept tangent, as `SpanLocate::clip_to` narrows one) is the design part.
