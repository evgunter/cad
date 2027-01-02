---
id: two-lines-over-a-short-overlap-refuse-on-a-point-past-the-short-one
kind: issue
title: Two spans of one line refuse where a short one ends near the long one's stop, on a point halfway to a foot that lies in no overlap
status: closed
opened: 2026-12-24
closed: 2026-12-25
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

## Closed 2026-12-25

Two lines that the pose reads as one ask the arcs' question of their one overlap
(`runs_along::run_of`), its length read along both lines. The pose above is one meeting
in both orders (`two_line_rows::a_short_span_of_a_line_is_read_alike_wherever_it_lies`),
and no line takes a witness.

**Two spans of one spline still do.** That a short overlap of theirs can refuse in one
order is written at `Found::finish`'s reading of a short overlap
(`crates/geom-brep/src/curve_pair.rs`, "On one spline that is what reads a short overlap").
