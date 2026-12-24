---
id: the-r3-quadric-lane-reads-a-far-pair-in-world-coordinates
kind: issue
title: the R3 quadric lane reads a far pair in world coordinates
status: open
opened: 2026-12-19
---


PR 9607 (U15) re-poses the plane × NURBS door, `pair_section`'s spline ×
implicit and spline-pair arms, `ImplicitSection::read_about` and
`Section::branch_about` about an anchor of the pair's own
(`crates/geom-brep/src/ssi/pose.rs`). The ℝ³ quadric lane
(`ImplicitPairR3`, `crates/geom-brep/src/ssi/system.rs:129`) is not
re-posed: its march and its certificate read both surfaces' forms about
their own frames in world coordinates, unchanged by that PR (its
deviation 5; the second review's spec-deviation note corrects the body's
first wording).

No suite row is red on it: the far quadric rows of
`crates/geom-brep/tests/m5_pr7_ssi.rs` certify or refuse as they did. The
hazard is the one U15 removed elsewhere: a far pair's residuals carry
rounding of its coordinates, not of its shape.

**Schedule**: measure first (a far quadric pair at the least admitted ε
under the `world-coordinates` reading against an anchored one); re-pose
through `Anchor` only if a row shows a refusal the anchor removes. After
PR 9607 merges, oneround.
