---
id: split-beside-a-nurbs-edge-refuses-run-edge-carrier
kind: issue
title: A split whose section join runs beside a spline edge refuses RunEdgeCarrierUnsupported, now also beside a cone's hyperbola
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by `shell/open-conic` (2026-12-23), reading the split's join for the
plane × cone hyperbola. Read, not run: a split of such a body by a plane
stops sooner today, at `Reduce(CurvedEdgeUnsupported)`, the reduction's
refusal of a curved edge that the plane touches or crosses in a kind it
does not cut. This refusal stands behind that one.

`crates/topo/src/chord_join.rs` `between_edge_is_section` asks whether the
one edge between two matched null edges lies in the splitting plane, so
that the edge itself can stand in for the section chord. A line's two ends
decide it, and a circle's or an ellipse's midpoint does. A spiric, a NURBS
or a periodic edge refuses `JoinError::RunEdgeCarrierUnsupported`.

A Boolean now leaves hyperbola and parabola arcs, stored as NURBS, on an
ordinary part (a hex nut's chamfer), so splitting that part by a plane
whose join runs beside such an arc meets the refusal. Before, only parts
with fitted section curves did.

## Fix

Decide the edge in the plane by its enclosure against it: the plane's
offset over a spline's control hull (weights positive) is a bound on the
whole edge, so a hull inside the zero band pins it in the plane, and one
definite off-plane point says it is not a stand-in.
