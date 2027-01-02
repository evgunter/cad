---
id: a-whole-loop-printed-twice-round-comes-in-once-round
kind: issue
title: An edge that is a whole ellipse, printed as a spline that goes round it twice, imports as once round
status: open
opened: 2026-12-27
priority: P3
cost: C
---

Found in a unit trial for the closed-form section (`analytic_pair` and
`cover_each_other`, `crates/step-import/src/build.rs`), with no whole file made: an
edge between a plane and a cylinder with one vertex, printed as a spline that goes
round their ellipse twice, is read as the ellipse once round. An exact print is
read so by `on_description`, as on main.

`runs_again` asks whether what a print has left outside its edge runs the edge
again. A closed print's two ends stand at the one vertex, so nothing is left
outside and it is not asked. The points built are the file's own, so no wrong shape
is known to come of it. An arc printed on round the ellipse refuses, and so does a
drill's mouth in a spline wall printed twice round.

## Done when

A whole loop whose print goes round it other than once refuses, saying so, on every
kind of built carrier.
