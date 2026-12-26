---
id: an-ellipse-edges-plane-is-stated-at-the-arcs-rounded-midpoint-not-at-its-stored-point
kind: issue
title: OnSurface::plane states an ellipse edge's plane at the arc's rounded span-middle point, not the point the conic stores
status: open
opened: 2026-12-13
priority: P2
cost: E
---



Filed by `conic/poly-topo` (PR 9144) at the CONIC orchestrator's ruling on its review (F3).

`crates/geom-brep/src/curve_pair/on_surface.rs` `OnSurface::plane` (its `Curve3::Ellipse` arm, about lines 1263–1277) states an ellipse edge's plane through `Conic::point_at` at the span's middle, with the stored axis and seam. That point is rounded (at the arc's coordinates and, away from an arc-held ellipse's anchor, at the semi-axis's scale), so the plane is a rounded copy of the conic's own. The circle arm keeps the circle's stored frame, which is exact.

The ruling: a conic's plane stands at the point the conic stores (its centre, or an arc-held ellipse's anchor), which lies in it exactly, with its stored axis. PR 9157 (`conic/three-doors`) added `Conic::plane()`, gated, the one home for the reading. PR 9144 reads it there for `crates/topo/src/ring_path.rs` `LoopArc::plane` and the boolean join's edge plane, in one counted scope (`ring_path::conic_plane`). This row is `OnSurface::plane`'s ellipse arm, which still stands at the span's middle: it reads `Conic::plane()` under the gate's attribute, as those do.
