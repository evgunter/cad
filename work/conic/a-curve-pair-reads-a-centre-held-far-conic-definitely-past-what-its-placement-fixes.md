---
id: a-curve-pair-reads-a-centre-held-far-conic-definitely-past-what-its-placement-fixes
kind: issue
title: curve_pair::meet answers definitely on a centre-held conic whose placement fixes its arc only past the band
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Found by `conic/level-jet`'s far probe (PR 9141, numbers on
`work/conic/the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect.md`
under "Measured far").

**The wrong answer.** b is a centre-held ellipse with semi-axes (1e6, 1e6/3), its
major vertex at (123.4, −56.7, 0) and its centre 1e6 m off. At ε = EPS_MIN, a
circle of radius 30 in b's plane, 50 m along b's arc, crosses the stored curve
9.4e-12 m deep (4.8 Kε; the truth is the exact-rational level of the stored
numbers along the circle's evaluated points). `curve_pair::meet` answers `Ok`
with no meeting, in both orders, through `coplanar_ellipses`'s `Level`
(`crates/geom-brep/src/curve_pair/pose.rs`, `level_on`), whose rounding there is
2.4e-10 m. The same pose with a radius-1 circle refuses. Every other far
centre-held read in the probe was right or refused, and every arc-held read
(576) was right.

**Why the level cannot remove it.** For a centre-held conic the stored point is
the centre, and the level is already read about it. The u·L sits in the
placement: such a conic "fixes a point of its arc only to the rounding of the
centre's distance and directions" (`crates/geom-core/README.md`, "Float
rounding"), and every reading of where it is, `point_at` included, carries it.
No re-posing about the stored point removes it.

**What decides it (orchestrator, 2026-12-13).** Not a charge on the level's jet:
that would overturn PR 7221's ruling ("re-posing, never charging"), and is
Ev's to change, not this row's. The kernel already refuses such a carrier where
a built body holds it: the edge certificate's `AnalyticRung3Refusal::KernelLimit`
("a carrier the kernel cannot read within the band", bound ≥ width;
`crates/geom-brep/src/edge_nurbs.rs`) refuses this carrier at L = 1e6 and
EPS_MIN. The wrong answer exists only at the curve-level door. So the row is
the door: `curve_pair::meet` refuses typed (its `KernelLimit` ending) on a
conic its own evaluator cannot read within the band, read the way the edge
certificate reads it, and decides nothing else differently.

**First, find out.** Whether any production path hands `curve_pair::meet` a
conic no certificate has read (a section curve before its edge is built, a
sweep's trial carrier). If one does, this row is P1. Once
`a-construction-whose-centre-runs-off-still-stores-a-centre` lands, no kernel
construction mints such a conic, and only a caller's own `Ellipse::new` with a
far centre reaches the door.
