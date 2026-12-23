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

**Two loops of one planar face are read on every carrier** (SECTARMS,
2026-12-23): check 9's arm 6 (`validate::spans_meet`) reads a ring against
its outer loop and against another ring through the same `meet`, spline
and spiric edges included, with no bound but the walk's own budget, whose
end refuses `RingContactUnread`. Over topo's and sweep's rows its costliest
pair, a torus section's spiric edge against a line, took 32 ms at opt 1.
