---
id: an-apex-images-rate-and-speed-bounds-refuse-through-the-singular-set
kind: issue
title: A cone image with an apex end has no rate box or speed bound: both refuse through the singular set, unmeasured against their readers
status: open
opened: 2026-12-22
priority: P2
cost: M
---


Filed by `sectcone/apex-arc-chart` (the unit that closed `a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart`), 2026-12-22. The code is PCERT's (`geom_brep::pcurve_cache`, `speed.rs`) and the reader that stops is TESS's (`mesh::chords`); the row is SECTCONE's because it is the next wall of SECTCONE's cone × curved apex poses.

## What

A spline carrier's projected image on a cone that reads an apex end (`ProjectedImage::apex`, the end span's reduced radial `G`) has no rate box and no speed bound:

- `ProjectedImage::rate_box` refuses `NoSpeedBound::ThroughSingularSet` for any image with a pole end or an apex end (`pcurve_cache/projected.rs`, the guard at the top of `rate_box`), as it does for a sphere's pole-ended conic;
- `speed::projected_speeds` reads the azimuth's bound over `Lever::Axis`, the parts' distance from the axis, which reads zero on the part ending at the apex, so it refuses the same way (`speed.rs` `over`).

Measured: the bodies `sweep` `a_ball_through_the_cones_apex_builds_in_every_order` builds (the ball within one face, `K` in place, ∪ ∩ ∖ with the cone first) pass tier 3, tier 3′ and the certificate, but `mesh::tessellate(&body, 5e-3, tol)` refuses `SphereTrimShape { face, edge, cause: ThroughPole }` on the cone face, at the section arc (`mesh/src/chords.rs`, `unbounded`). The off-apex ball of the same file meshes in all three ops.

## The likely shape

The sphere's pole end has its own azimuth speed in closed form (`speed::pole_azimuth_speed`). The apex end's azimuth is `G`'s direction on the end span, so its speed is `|G × G′|/|G|²`, bounded on each part of the span by `G′`'s Bézier controls over `G`'s box's distance from the origin, which the sector condition already decides positive, by its sign on such an image (`projected::piece_sector`, `hull_sector`, under `Positivity::Sign`); off the end span the parts read their own levers as now.

## Done when

The pinned bodies mesh, or stop past the chord schedule with a different named refusal, at ε 1e-6, 1e-9 and 1e-12.

## Since `sectarms/a-loop-on-a-spline-chart`

The speed bound reads the reduced radial's turning speed on an end span
(`pcurve_cache/speed.rs`, `end_azimuth`), and every body that
`sweep`'s `a_cone_with_a_ball_or_a_cone_in_every_order` builds meshes, at
1e-9, 1e-6 and 1.37e-12: a ball, a rod and a second cone through the cone's
apex, in place and moved (its `outcome` asks each for a checked mesh).
`rate_box` still refuses for an image with a pole or an apex end; its
readers are `topo`'s injectivity rules, and nothing measured here reached
one.
