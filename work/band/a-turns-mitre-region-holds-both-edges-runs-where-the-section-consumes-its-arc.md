---
id: a-turns-mitre-region-holds-both-edges-runs-where-the-section-consumes-its-arc
kind: issue
title: "A turn's mitre region is built a second time beside blend::reach's, and holds both edges' whole runs where the section consumes only the mitre arc"
status: open
opened: 2026-12-11
priority: P3
cost: M
---

`sweep::blend::open::planar::mitre_region` is the ball `cylinder_cylinder_section` reads a fillet turn's pose across. It holds both bands over their edges' whole runs, out to each edge's far end (`topo::edge_cover` hulled with the trimlines' covers). What the section consumes is the mitre arc, from `TurnMeet::crossing` to the foot or the overrun's end, which stands within a few setbacks of the vertex.

`CylinderCylinderPose::decide` levers `cc_axes_parallel` across that ball (`Reach::lever_between`). The row is two-sided: Zero refuses the mitre and nonzero serves the bisector ellipse. A lever about an edge length where the arc's own reach is a few `r` over-states it by about edge length / `r`. The extent docs bar exactly that ("no longer than the caller's own measure of that region", `geom_brep::extent` module docs, on `Reach`). On a near-collinear turn it decides crossing axes on a tilt the band holds at the arc.

Owed: decide whether the section's region is the bands or the mitre arc, and read the ball off that. The arc's region would be the triangle of the vertex, the crossing and the foot or end; whether that is sourced, through the trimlines' covers over the turn's run-out alone, is part of the question. Then add a near-collinear turn row that pins the verdict.

## Merged from `the-mitre-region-is-a-second-construction-of-a-bands-region-at-a-turn` (2026-12-24, tracker clean-up)

*The mitre section's region is a second construction of a band's region at a turn, beside blend::reach's*

`sweep::blend::reach` already models a straight band's region, including how it ends at a mitre and at an overrun (the module docs' "The region", `crates/sweep/src/blend/reach.rs` ~34-42). The region is the cross-section bounded by the supports, the rays through the feet and the disk through the edge point, run over the edge's window and closed by the face it runs into. `sweep::blend::open::planar::mitre_region` builds a second region for the same band at the same turn: the hull of the edge's and trimlines' covers, for the mitre section's ball.

Two readings of one region can disagree about where the band ends. Owed: whether one home can serve both. Either `mitre_region` reads its ball off `reach`'s region, or both read one band-at-a-turn region; or the PR closing this row says why the two must differ (one is an exact membership test, the other a cover for a ball).
