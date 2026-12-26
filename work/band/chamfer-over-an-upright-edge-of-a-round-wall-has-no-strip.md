---
id: chamfer-over-an-upright-edge-of-a-round-wall-has-no-strip
kind: issue
title: "blend: a chamfer refuses at an upright edge between a flat and a round wall: the pair has no strip"
status: open
opened: 2026-12-25
priority: P1
cost: H
refs: [a-chamfer-over-a-plane-cylinder-edge-has-no-arm, the-chamfers-corner-patch-over-a-round-wall-is-not-built]
---

A half-disc plate's upright edges, where the flat wall meets the round one
along a line, refuse the chamfer: `ChamferArmUnsupported`, whatever else is
asked for with them. The fillet builds there. Bevelling every edge of a
D-shaped or pie-shaped plate is the everyday request that meets it. There is
no way round: the uprights refuse alone too.

The definition is settled (`crates/sweep/README.md`, "What a blend means"):
each foot stands at distance `d` from the edge in a straight line, in the
plane square to the edge. So on the round wall the foot is where the circle
of radius `d` about the edge's point crosses the wall's circle: the setback
is the **chord**, and not the arc along the wall. On a wall of radius 1 m
the two differ by 5.2 µm at 0.05 m, 0.04 mm at 0.1 m and 1.1 mm at 0.3 m.

**What it takes.** The feet are at one place in every section, so both
trims are lines along the edge and the band is a plane strip through them:
closed form, a third row of the chamfer's arm table
(`crates/sweep/src/blend/arms.rs`), beside plane and plane. The same holds
for a line edge between two cylinders with parallel axes. Everything after
the arm is the ruled fillet's carve, cut off by the flat face at each end.
