---
id: an-edges-side-takes-a-spline-faces-arm-into-t-as-a-constant
kind: issue
title: An edge's side reads a spline face's curvature arm into its scalar as a constant
status: open
opened: 2027-01-02
priority: P2
cost: E
---

`crates/geom-core/README.md`'s DL5.2 says that a bound is decided at `f64`
or is an allowance of a margin, and never becomes a `T`. `Normals::of`
(`crates/geom-brep/src/claim/edge.rs`) reads how fast a spline face's normal
can turn by the chart's arm (`NurbsLaneOf::chart_arm`), which is a bound in
`f64`, and enters it by `Real::from_f64`, so at the symbolic scalar it is a
constant of the model. It is folded there with a run's length, which is
measured at the scalar.

`work/scalar/` has the same class of site for a screw's wall:
`a-screw-walls-certified-bounds-enter-as-t`. The cure is the same: what the
arm is compared with (`at_least(arm, run)`) is decided at `f64` on the run's
enclosure, or the arm is an allowance of the margin.
