---
id: the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges
kind: issue
title: tier 3's self-meeting arm skips a planar loop's spiric, NURBS and periodic edges, so a solid whose outline crosses itself finishes
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P0
cost: M
branch: restfront/spline-loops
pr: 10556
refs: [tier3-never-checks-a-planar-loop-is-simple, a-curved-faces-loop-that-crosses-itself-passes-tier-3, a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3]
---

**A closed solid with a planar face whose outline crosses itself on a
spline side finishes.** SECTARMS built it, with the helpers of
`crates/sweep/tests/walls_of_one_solid_that_cross.rs`:
`bowed(&extruded(outline, 0.5), Sheet::Spline, 0.0)`, where `outline` is the
one loop (−5, 0), (−1, 0), (1, 0), (5, 0), (5, 0.6), (−5, 0.6) with bulge
−0.3 on the side from (−1, 0). One wall of the flat plate is moved onto a
quadratic sheet bowed out through the plate's far side, so both caps'
outlines cross there. Commit `74dac2572d` on
`sectarms/ring-crosses-its-outer-loop` runs it. Run on PR 9830's head
`06ab8483787`, it passes the finish. Hence P0.

Tier 3's self-meeting arm (`crates/topo/src/loop_crossing.rs`, called from
`loop_crossing_errors` in `crates/topo/src/validate.rs`) reads every two
edges of a planar loop through `geom_brep::curve_pair::meet`, but only
where both carriers are ones `validate::reads_carrier` names: `Line`,
`Circle` or `Ellipse`. For a spiric,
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

## Closed (2026-12-24)

PR 10556 reads every two edges of a planar loop, and an edge against
itself, on every carrier. A pair that the reader would walk is asked first
whether it stands apart (`geom_brep::curve_pair::apart_past_ends`), which
control nets answer, so two long splines close beside each other cost no
walk. SECTARMS' body refuses `LoopCrossesItself` on both its caps. What is
left is undecided, and never passed: two smooth splines that meet at no
angle (`a-kiss-of-two-smooth-splines-on-one-loop-is-undecided`), and a
spline edge that turns back as tightly as at a cusp, which the band cannot
tell from one.
