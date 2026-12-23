---
id: a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval
kind: issue
title: An edge against a spline face is split at a boundary meeting whose parameter has a zero tangent at Dual<Interval>
status: closed
opened: 2026-12-23
priority: P1
cost: E
branch: scalar/a-spline-faces-split-keeps-its-tangent
closed: 2026-12-23
pr: 10047
---


Found by the trim-side unit (PR 9799), reading what a search hands a
body as a split parameter.

**What is wrong.** `spline_face`'s `Boundary::Meets` arm
(`crates/topo/src/boolean/reduce.rs`) splits the edge at the parameter
`t` the boundary pass gives, and the boundary edge at the one beside it
(`carrier_cross::Held`). Where the pair has no closed form the pass
finds both by the curve-pair walk, whose polish at an enclosure scalar
re-enters its iterate through `from_computed`
(`crates/geom-brep/src/curve_pair/polish.rs`, `pair_held`). At
`Dual<Interval>` that is a zero tangent, whatever the inputs carry, and
the body stores it.

**Measured** on PR 9799's branch by a probe that was not kept, through
`geom_brep::curve_face::boundary` at `Dual<Interval>`, ε 1e-9: a cubic
with control points `(−0.12, 0)`, `(−0.02, 0)`, `(0.08, 0.01)`,
`(0.18, 0.02)`, sliding along `x` at unit rate, against the line
`x = 0`. The model's crossing is at `t = 0.4`, where the cubic's speed
along `x` is `0.3`, so `dt = −3.33`. The pass answers `t = 0.4` with
tangent `[0, 0]`, and the line's own parameter `1.00416` with tangent
`[0, 0]`, where the model's is `−0.048`. At `Dual<f64>` the polish keeps
its tangent: the same reading of a straight cubic against a face's trim
gives the model's.

**What would fix it.** `curve_face::stored_beside` reads the tangent
back from the equation the place solves, and refuses typed where the two
curves are parallel; the trim side of a crossing takes it. The arm needs
it for both parameters.

## Re-measured (2026-12-23, the unit's lane)

The premise holds. Two corrections to what is above:

- **The line's model tangent is `−0.064`, and not `−0.048`.** The cubic is `(0.3t − 0.12, 0.03t² − 0.01t³)`, so at `t = 0.4` its speed along `y` is `0.06t − 0.03t² = 0.0192`, and `0.0192 · (−1/0.3) = −0.064`.
- **A closed form does not save the tangent.** The pose's candidates are polished by the same `pair_held`, so at `Dual<Interval>` a line × circle or a circle × ellipse meeting has a zero tangent too. The arms that read those are on `other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval`.

## The other parameter is searched for again (2026-12-23)

From a read of the code by the orchestrator, not run. `stored_beside` (`crates/geom-brep/src/curve_face/store.rs`) takes the member's place from a foot searched from the middle of the member's span, and reads its slope at `Foot::seed`, which certifies nothing: on a spline it can be another branch's stationary point. So where a long spline member comes near the span's point at two places, a dual may get a wrong tangent and no refusal. The meeting that the caller holds has the member's own parameter. That parameter should come in with the member.

Run, and it holds. On the skewed parabola `(3s² − 2s, 12s(1 − s))` met at `s = 0.1`, the search from the middle ended on the other arm and the edge's tangent read `−1.5638` where the model's is `−24/11`, at `Dual<f64>` too. The member's place now comes in with it.

## Closed by PR 10047 (2026-12-23)

`reduce::spline_face` stores both parameters of a boundary meeting through
`curve_face::stored_beside`, by `carrier_cross::stored_meeting`, and the
trim side takes the same helper. The door no longer searches for the
member's place: the meeting that was read carries it
(`TrimMember::Edge(span, u)`). That search was a second fault. On a
skewed member it ended on another arm, and the tangent was the wrong
arm's at any dual, with no refusal.

At `Dual<f64>` this also corrects a meeting at the middle of a span,
which the walk hands on as a constant. Two things are left, each on its
own row: `stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64`
and
`other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval`.
