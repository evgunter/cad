---
id: the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges
kind: issue
title: tier 3's self-meeting arm skips a planar loop's spiric, NURBS and periodic edges, so a solid whose outline crosses itself finishes
status: open
opened: 2026-12-22
priority: P0
cost: M
refs: [tier3-never-checks-a-planar-loop-is-simple, a-curved-faces-loop-that-crosses-itself-passes-tier-3]
---

**A closed solid with a planar face whose outline crosses itself on a
spline side finishes.** SECTARMS built it with the helpers of
`crates/sweep/tests/walls_of_one_solid_that_cross.rs`:
`bowed(&extruded(outline, 0.5), Sheet::Spline, 0.0)`, where `outline` is
the one loop (−5, 0), (−1, 0), (1, 0), (5, 0), (5, 0.6), (−5, 0.6) with
bulge −0.3 on the side from (−1, 0). (At commit `74dac2572d` that file
runs it as "outline, spline"; no row holds it now.) One wall of a flat plate is moved onto a quadratic sheet bowed out through the
plate's far side, so both caps' outlines cross there. Run on PR 9830's head
`06ab8483787`, it passes the finish. Hence P0.

Tier 3's self-meeting arm (`crates/topo/src/loop_crossing.rs`, called from
`loop_crossing_errors` in `crates/topo/src/validate.rs`) reads every two
edges of a planar loop through `geom_brep::curve_pair::meet`, but only
where both carriers are a `Line`, `Circle` or `Ellipse`. For a spiric,
NURBS or periodic carrier the reader's table
(`geom_brep::curve_pair::method`) answers `Method::Walk`, whose cost no
closed form bounds, and the arm runs on every planar face of every
validated body. So a planar loop that crosses or touches itself along such
an edge passes tier 3 with nothing handed to the gate, against DESIGN's
"Tier 3 never passes as apart two parts of the boundary it cannot read".
Every extruded spline profile has two such caps.

What would close it: the same `meet` behind a cost bound (only pairs whose
boxes meet, or a cap on the walk's pieces that escalates past it), and a
departure read off a NURBS end, since the sector reading has none
(`SelfMeetingUnread::Unsided`). Rows: SECTARMS' body refuses, a planar
sheet whose NURBS edge passes through one of its own vertices refuses or
is read as the touch it is, and valid spline-profile bodies still finish.

A curved face's loops are
`a-curved-faces-loop-that-crosses-itself-passes-tier-3`.

## 2026-12-23 (from SECTARMS): two loops of one face wait on this too

Check 9 reads a ring against its outer loop and against another ring
through the same `meet` (`validate::spans_meet`, arm 6), on the carriers
that `loop_crossing::reads_carrier` names. It is the arm's own test, now
one function. Widening it here widens both, with no change to arm 6. Until
then a solid whose spline hole runs out through its plate's side on a flat
cap, or through another hole, finishes
(`a_wall_bowed_through_the_outline_on_a_flat_cap_is_found`, which takes a
refusal or `clearance::embedded`'s `Crosses`).

**Measured with the test open to every carrier.** Over topo's and sweep's
rows, no pair on a spiric or spline was refused: 48 pairs with a spiric at
ε 1e-9 in the per-PR set, and 4,917 with a spiric and 144 with a spline in
the part of the slow set that ran (1,569 of 2,264 tests, stopped at 8 s
each). The costliest, a torus section's spiric edge against a line, took
32 ms at opt 1. None of them held two splines.

**Two splines that run side by side refuse though they stand apart**: they
use up `meet`'s budget (`MeetFault::Unsettled(Exhausted)`). On the reader
alone, opt 1, ε 1e-9, two clamped cubics round a circle of radius 1 over
6 rad, the same ±0.02 wave on both, the second moved out by the gap:

| spans | gap 0.05 | 1e-3 | 1e-5 | 1e-7 |
|---|---|---|---|---|
| 1 | apart, 2 ms | apart, 18 ms | exhausted, 20 ms | exhausted, 13 ms |
| 8 | apart, 8 ms | apart, 10 ms | exhausted, 12 ms | exhausted, 12 ms |
| 32 | apart, 12 ms | exhausted, 22 ms | exhausted, 22 ms | exhausted, 27 ms |
| 128 | apart, 48 ms | exhausted, 62 ms | exhausted, 70 ms | exhausted, 72 ms |

A thin skin between a spline outline and a spline hole is such a pair, so
widening the test alone would refuse honest bodies. The walk's budget does
bound the cost of a pair. What it lacks is an answer, and reading the pair
a piece at a time, each within its own budget, as `curve_pair::beside`
reads a kept side, is the likely one: two spans are apart where every two
of their pieces are.
