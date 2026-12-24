---
id: a-two-edge-trim-loop-on-a-spline-face-has-no-volume-lane
kind: issue
title: A spline face whose trim loop is two chart images has no volume lane, so a ball's common part with a lofted wall refuses VolumeUncomputable
status: closed
opened: 2026-12-11
priority: P2
cost: M
closed: 2026-12-23
refs: [a-ringed-spline-face-has-no-volume-lane, the-join-reads-a-spline-implicit-section]
---



Filed by SECTARMS's `sectarms/join-spline-edge-in-face`, whose result
check lets a ball across the loft prism's wall reach the result's
measurement.

## Finding

`geom_brep::props::quad::trimmed::trimmed_patch_face_rounds`
(`crates/geom-brep/src/props/quad/trimmed.rs`, its entry guard, and again
on each round's `trim_cells`) refuses `PropsError::QuadratureUnsupported
{ what: "a trim loop of fewer than three chart images — a region with no
interior for Green's theorem to bound" }` for a trim loop of two chord
images. Two curved images do bound an interior: a lune.

Measured at ε 1e-9 and 1e-6: `sweep`
`a_partner_across_a_lofted_wall_is_joined_on_its_section_value::a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest`,
a ball (r 0.25) across the loft prism's flat wall (`y = 1`) or its
flared wall (`y = −1`) and its floor. `prism ∩ ball` and `ball ∖ prism`
build and refuse at the result gate: `ResultInvalid { NotFinished {
VolumeUncomputable { source: Face { source: QuadratureUnsupported { .. } } } } }`
on a NURBS face. That face is the wall's piece inside the ball, bounded
by the sphere × wall chord and the piece of the wall's bottom rim
between the chord's ends: two edges, two chart images. The unions and
`prism ∖ ball`, whose wall keeps the rest of its face, measure within
their brackets of an independent quadrature.

## What would close it

The trimmed lane reads a two-image loop (each image cut at its midpoint,
or the guard read as "no area", which a lune is not), and the two rows
above build at the common part `ball_inside_the_prism` gives.

## Closed (2026-12-23, `sectarms/a-loop-on-a-spline-chart`, landed by `sectarms/a-ring-on-a-spline-face`)

One or two net images bound a region, and the trimmed lane reads it; one or
two straight sides still refuse. The two rows above build at
`ball_inside_the_prism`'s common part.
