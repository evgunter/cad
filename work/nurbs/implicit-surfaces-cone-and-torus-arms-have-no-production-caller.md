---
id: implicit-surfaces-cone-and-torus-arms-have-no-production-caller
kind: issue
title: geom_core's ImplicitSurface keeps its Cone and Torus arms with no production caller
status: closed
opened: 2026-11-21
closed: 2026-12-24
priority: P4
cost: C
---

Filed by `sectcone/one-limb-two-reader`, which moved the search's
analytic limb 2 onto the edge certificate's reader and deleted
`ssi::certify::composite_form`, the one production caller of
`compose::ImplicitSurface`'s `Torus` arm.

`geom_core::spline::compose::ImplicitSurface` keeps a production caller
in `crates/step-import/src/recognize_curve.rs` (`composite_sup`,
`composite_sup_within`), which builds `Plane`, `Sphere` and `Cylinder`
only. Its `Cone` arm (`tan_half_angle: f64`, a transcendental of the
stored angle taken in `f64`) and its `Torus` arm now have callers only
in `compose.rs`'s own tests and in `crates/geom/tests/curves/`
(`review_m5_pr4_adversarial.rs`). The canonical form
(`canonical_form::CanonicalSurface`, enclosure-valued coefficients) is the one
every certificate reads. Retire the two arms, or say what they are
kept for.

## Evidence from `embed/torus-carrier` (2026-12-06)

The embedding certificate's separator (`crates/topo/src/injective.rs`,
`enum Implicit`) gained a torus arm and does not read either spelling
here: its `ψ` is a distance less a radius, in metres, so a difference in
it is a length (`Psi::lipschitz` is one), where `ImplicitSurface::Torus`
and `CanonicalSurface::Torus` are residuals in metres⁴. It does spell the
same quartic once, in `Trig::psi`, along a conic image as trig
coefficients, divided by `r(R² − r²)` to read back a bound on `|ψ|` in
metres; that is a third home of the factorization
`((ρ − R)² + h² − r²)((ρ + R)² + h² − r²)` beside `CanonicalSurface`'s
doc, not a caller of either type. Nothing here bears on retiring the
`f64` `ImplicitSurface::Torus` arm.

## Closed, 2026-12-24 (ONECOPY)

Both arms are deleted. The tests that composed a cone and a torus read the
canonical form instead (`canonical_composite`), and the cylinder's and
sphere's arms read `geom_core::canonical_form::round`.
