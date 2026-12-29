---
id: a-crossings-reach-is-read-back-out-of-the-ends-it-was-added-to
kind: issue
title: Crossings::reach reads a crossing's reach back out of the two ends it was added to
status: open
opened: 2026-12-23
priority: P2
cost: E
---

`topo::ray_walk::Crossings::push_reaching` stores a crossing's reach as
the span `(at − r, at + r)`, and `Crossings::reach`, which `closest`
orders by, takes `r` back out as `(to − at).max(at − from)`.

Suspected by the turned-pin census lane from the same shape in the
census's pierce span; **read, not measured here**: where `at` is a
quotient or a root that moves over the box, its second-order remainder
is counted in `at` and again in the end, and the two do not cancel, so
a reach that is a rounding reads as wide as the box squared. At `f64`
the digits of a small `r` are lost.

What cured it there: hold the middle and the half-width and derive the
ends. Here `spans` would keep the reach `push_reaching` was given, with
`push_span`'s own ends as they are. Measure first: whether any ray is
set aside on it. (BOXFINISH solid-rays lane, 2026-12-23)
