---
id: a-curve-pair-reads-a-centre-held-far-conic-definitely-past-what-its-placement-fixes
kind: issue
title: curve_pair::meet answers definitely on a centre-held conic whose placement fixes its arc only past the band
status: open
opened: 2026-12-13
priority: P1
cost: M
branch: conic/far-touch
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

## Found out (conic/far-touch, 2026-12-13)

**Yes: four production paths hand `curve_pair::meet` a conic that no certificate has read.** That makes this row P1.

- topo's glued coaxial-tangent locus (`Locus::Rim`, a circle computed from the operand surfaces and never an edge). It reaches `meet` through `boolean/reduce.rs` `touch_on_glued_locus`, and through `boolean/mod.rs` `boundary_cuts` via `curve_face::located`.
- topo's ring path (`ring_path.rs` `spline_crossings`): fresh path-piece circles against spline arcs.
- sweep's loft (`loft/stacking.rs` `arc_pair_meets`): profile arcs placed in the user's sketch plane, never certified.
- step-import (`knot_split.rs` `split_face_once`, `normalize/singularity.rs` `first_hit`): the file's raw CIRCLE and ELLIPSE carriers, before any certify.

Even a certified edge reaches the certificate's `KernelLimit` only on the `Intersection` description arm (`certify.rs` → `analytic_edge_limbs`).

**The door, and why it is not the certificate's reading.** `curve_pair::read_within_rounding_reach` (PR 9160) refuses a pair past the band's rounding reach. It reads R through `Tolerance::rounding_reach` at the band's own ε and K, against the farther span's reach, and refuses with the existing typed `Unsettled::KernelLimit`.

The certificate keeps its limb-2 reading. It builds its net in the operand surface's frame and asks whether the carrier lies on that surface within the band. That is a different question, read re-posed, and adding the R predicate there could refuse edges it certifies today.

