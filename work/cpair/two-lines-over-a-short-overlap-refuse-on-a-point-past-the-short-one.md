---
id: two-lines-over-a-short-overlap-refuse-on-a-point-past-the-short-one
kind: issue
title: Two spans of one line refuse where a short one ends near the long one's stop, on a point halfway to a foot that lies in no overlap
status: open
opened: 2026-12-24
priority: P3
cost: E
---

What is left of `a-halfway-witness-past-the-other-span-is-held-though-it-lies-in-no-overlap`
now that two arcs of one conic read their run by its length
(`crates/geom-brep/src/curve_pair/runs_along.rs`).

**Measured** at `meet`, `f64`, ε 1e-9: a line's span `[0, 33]`, and one of the same
line `6.8 ε` long that ends `13.9 ε` before 33. Both orders refuse, on a point
`3.55 ε` past the short one's end (`SpanRead::EndChord`). The same short span
`13.9 ε` from the long one's start, or in its middle, is one meeting in both.

Two lines whose overlap is not decided past the band
(`EdgePairPose::Overlap`) still look for a run at the points of
`Span::witness_params`, and one of those can lie in no overlap. Two spans of one
spline take theirs from there too; whether they refuse so was not measured.

It costs an answer and never gives a wrong one.

**What may cure it for lines.** The arcs' question: short of the escalation at
every member there is no run and the ends answer, and neither refuses.

**Done** when the pose above is one meeting in both orders.
