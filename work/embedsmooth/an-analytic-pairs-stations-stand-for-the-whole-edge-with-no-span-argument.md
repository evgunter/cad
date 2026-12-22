---
id: an-analytic-pairs-stations-stand-for-the-whole-edge-with-no-span-argument
kind: issue
title: Beside analytic faces alone the stations' agreement stands for the whole edge, its class, sign and tangency, with no argument over the spans between them
status: closed
opened: 2026-12-15
priority: P1
cost: M
closed: 2026-12-20
---


## What

`WedgeWalk::spanned` (`crates/geom-brep/src/edge_wedge.rs`) returns the
stations' reading unchanged where both faces are analytic: a crease's
class and sign, and a seam's or a wedge end's tangency, stand for the
whole edge on the certification schedule's seven interior stations
alone. C7 (`crates/geom-brep/README.md`) states what the stations prove
(a class or sign that changes between them is refused,
`MixedDihedral`), but nothing bounds the dihedral between two stations
that agree. The second-order walk's drift bound
(`tangent_span_bounds`, `crates/geom-brep/src/tangent.rs`) bounds
`κ_rel`'s drift, not the first-order reading, and is absent off its
lane (`WalkSpan::along` reads `None` there, and the walk answers
`Separated` while the seam's class still stands).

This is the same gap PR 9344 closed beside a spline face (Review A F1 on
that PR showed what it admits there), checked against the analytic walk
as that review's dispatch asked. No analytic witness is built: for an
analytic pair the dihedral along the carrier is not free, a tangency at
an isolated point is a singular point of the faces' intersection, and
two of those inside one span are needed to hide a flip between agreeing
stations, which no corpus pair is known to place. `dihedral.rs`'s
`must_carry_over_edge` states, for the joins this kernel mints, why the
extra stations never disagree, and says itself that none of those facts
licenses reading fewer stations.

## Probe

Review A's wavy wall adapted to this walk: the crease bound PR 9344
built (`WedgeWalk::covers`, with `implicit_turn` for an analytic face)
already reads analytic faces, so the first step is a census that runs it
over every analytic-pair crease check 4 classes and lists the creases it
does not carry. Each such edge is a candidate witness to try for a
hidden flip; a tangency needs the argument
`a-tangency-beside-a-spline-face-is-not-carried-across-its-spans` owes,
or the tangency certificate's tube where its drift bound reaches.

## Owed

A span argument for the analytic walk too, or a stated reason, held
where it binds, why the stations suffice for the analytic pairs the
fold is handed.

**Closed 2026-12-20 by PR 9514**, the whole-edge contact reader.
