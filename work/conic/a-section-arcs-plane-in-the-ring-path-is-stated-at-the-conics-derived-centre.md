---
id: a-section-arcs-plane-in-the-ring-path-is-stated-at-the-conics-derived-centre
kind: issue
title: topo ring_path's LoopArc::plane states a section arc's plane at the conic's frame, the derived centre for an arc-held ellipse, and plane_roots and misses_in_plane read pieces across it
status: closed
opened: 2026-11-24
closed: 2026-12-24
priority: P2
cost: M
refs: [an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre, two-conics-are-compared-through-three-doors]
---


Filed by `oneround/conic-pair-readers` (PR 7543, 2026-11-24), at the ONEROUND orchestrator's direction. The evidence is GERM's (PR 7553, the sections appended to `work/oneround/an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre.md`, "From GERM (2026-11-23, PR 7553)…"). It is outside `curve_pair/`, so PR 7543 does not convert it.

`crates/topo/src/ring_path.rs`, `LoopArc::plane` (about line 938): a conic loop arc's `SectionArc` states its plane as `c.conic().frame()`. For an ellipse held on its arc (every flat cone section since #7203) that frame's origin is the derived centre, which can stand off the true plane by `u·far` along the normal (`far` the centre's distance from the arc). `plane_roots` and `misses_in_plane` read the path's pieces across that plane, so a piece within the band of the arc's own plane can be read off it by the centre's rounding.

The fix GERM states: the plane through a point the conic stores or evaluates on its arc, which lies in the plane exactly, with the stored axis. `curve_pair`'s `OnSurface::plane` does so in PR 7543, at the edge's point at the span's middle with `Conic::axis_unit`. Not measured here: a pose that `ring_path` decides wrongly on this.

## Closed by PR 9144 (`conic/poly-topo`, 2026-12-13)

`LoopArc::plane` now stands the section arc's plane at the point the conic stores (its centre, or the anchor of an ellipse held on its arc), read through the gated `Conic::plane()` in one scope (`ring_path::conic_plane`, counted by the centre census), with the stored axis and seam: that point lies in the plane exactly, so the plane is the conic's own at every holding, and `plane_roots` and `misses_in_plane` read the pieces across it. `ring_path::tests::a_section_arcs_plane_stands_at_the_point_its_conic_stores` holds it against an exact oracle (the origin's exact height over the plane through the stored point, and the axis bit for bit) for an arc-held ellipse over a span beside its anchor and one a radian on, a centre-held ellipse and a circle, semi-axes 1e2 to 1.7e6; the derived centre stood 1e-13 m off at 1e4 and 4e-11 m at 1.7e6. The boolean join's edge plane (`bool_connect`'s edge-plane lane) reads the same point. `misses_in_plane`'s own one-circle test compares two conics' centres and stays with `two-conics-are-compared-through-three-doors`. `Conic::plane()` (PR 9157) is the one home of the reading; `an-ellipse-edges-plane-is-stated-at-the-arcs-rounded-midpoint-not-at-its-stored-point` is `curve_pair`'s `OnSurface::plane`'s copy.

## Closed (2026-12-24, tracker clean-up): fixed

By PR 9144, as the section above says; the header was not moved then. `ring_path::conic_plane` (`crates/topo/src/ring_path.rs`) reads `Conic::plane()`, at the point the conic stores.
