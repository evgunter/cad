---
id: a-blend-against-a-spline-or-a-spindle-is-not-fitted
kind: issue
title: A blend with no closed form is not fitted where a support is a spline, a spindle or a stretched quadric
status: open
priority: P1
cost: H
opened: 2026-12-28
refs: [a-blend-against-a-cone-or-a-torus-is-not-fitted]
---

`geom_brep::fit_blend_spec` and its certifier serve the kinds whose signed
distance has a closed form (`crates/geom-brep/src/distance_form.rs`): the
plane, the cylinder, the sphere, the cone and the ring torus. Any other
refuses `BlendDescriptionError::Support`. What each needs is read in
`crates/geom-brep/src/blend_fit/support.rs`: the distance and its
derivatives in `f64`, a `Level` for the certificate, and the radii of the
balls that rest on it from each side, which the chamfer's proof of one foot
a side is stated in.

- **A spindle sheet** is the torus's distance with the circle on the far
  side of the axis from the lemon's sheet. Its `Level` is the ring's with
  the sign of `R` turned, and it has two apexes past which a foot leaves
  the sheet, as a cone's does at its one. It is a kind of `DistanceForm`
  too, so the growth of a blend would read it. The arms with a closed form
  refuse it as well (`a-blend-against-a-spindle-sheet-refuses`).
- **A spline, or a fitted surface**, has no distance in closed form. The
  certificate would carry the foot curve on it as one more spline, found
  again and admitted.
- **An elliptic cylinder or a spheroid** has none either: the nearest point
  is a root of a quartic. The foot curve serves here as on a spline.
