---
id: a-turns-mitre-region-holds-both-edges-runs-where-the-section-consumes-its-arc
kind: issue
title: A turn's mitre section is levered over both edges' whole runs, where it consumes only the mitre arc
status: open
opened: 2026-12-11
priority: P3
cost: M
---

`sweep::blend::open::planar::mitre_region` is the ball `cylinder_cylinder_section` reads a fillet turn's pose across. It holds both bands over their edges' whole runs, out to each edge's far end (`topo::edge_cover` hulled with the trimlines' covers). What the section consumes is the mitre arc, from `TurnMeet::crossing` to the foot or the overrun's end, which stands within a few setbacks of the vertex.

`CylinderCylinderPose::decide` levers `cc_axes_parallel` across that ball (`Reach::lever_between`). The row is two-sided: Zero refuses the mitre and nonzero serves the bisector ellipse. A lever about an edge length where the arc's own reach is a few `r` over-states it by about edge length / `r`. The extent docs bar exactly that ("no longer than the caller's own measure of that region", `geom_brep::extent` module docs, on `Reach`). On a near-collinear turn it decides crossing axes on a tilt the band holds at the arc.

Owed: decide whether the section's region is the bands or the mitre arc, and read the ball off that. The arc's region would be the triangle of the vertex, the crossing and the foot or end; whether that is sourced, through the trimlines' covers over the turn's run-out alone, is part of the question. Then add a near-collinear turn row that pins the verdict.
