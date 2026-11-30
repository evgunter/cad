---
id: a-section-arcs-plane-in-the-ring-path-is-stated-at-the-conics-derived-centre
kind: issue
title: topo ring_path's LoopArc::plane states a section arc's plane at the conic's frame, the derived centre for an arc-held ellipse, and plane_roots and misses_in_plane read pieces across it
status: open
opened: 2026-11-24
priority: P2
cost: M
refs: [an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre, two-conics-are-compared-through-three-doors]
---


Filed by `oneround/conic-pair-readers` (PR 7543, 2026-11-24), at the ONEROUND orchestrator's direction. The evidence is GERM's (PR 7553, the sections appended to `work/oneround/an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre.md`, "From GERM (2026-11-23, PR 7553)…"). It is outside `curve_pair/`, so PR 7543 does not convert it.

`crates/topo/src/ring_path.rs`, `LoopArc::plane` (about line 938): a conic loop arc's `SectionArc` states its plane as `c.conic().frame()`. For an ellipse held on its arc (every flat cone section since #7203) that frame's origin is the derived centre, which can stand off the true plane by `u·far` along the normal (`far` the centre's distance from the arc). `plane_roots` and `misses_in_plane` read the path's pieces across that plane, so a piece within the band of the arc's own plane can be read off it by the centre's rounding.

The fix GERM states: the plane through a point the conic stores or evaluates on its arc, which lies in the plane exactly, with the stored axis. `curve_pair`'s `OnSurface::plane` does so in PR 7543, at the edge's point at the span's middle with `Conic::axis_unit`. Not measured here: a pose that `ring_path` decides wrongly on this.
