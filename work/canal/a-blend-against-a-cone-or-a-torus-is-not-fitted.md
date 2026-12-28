---
id: a-blend-against-a-cone-or-a-torus-is-not-fitted
kind: issue
title: A blend with no closed form is not fitted where a support is a cone, a torus or a spline
status: dispatched
priority: P1
cost: M
opened: 2026-12-24
branch: canal/cone-torus-fit
---


`geom_brep::fit_blend_spec` and its certifier serve a blend whose
supports are planes, cylinders and spheres. Any other kind refuses
`BlendFitError::Support`. The kind is read in one file,
`crates/geom-brep/src/blend_fit/support.rs`: a `Shape`, its distance and
normal in `f64`, and its `Level`, which gives the certificate a
polynomial that is small where the curve is on the offset sheet, a
polynomial near the unit normal with a bound on how near, and a bound on
the second derivative of the distance. Nothing else of the fit or the
certificate names a kind.

What each kind needs:

- **A cone.** With `q` the offset square to the axis, `h` the height from
  the apex and `α` the half-angle, the signed distance is
  `|q| cos α − h sin α`. The length `|q|` enters by itself, so the trick
  that serves a cylinder (read `q·q − D²` and divide by `|q| + D`) has no
  constant `D` to use. One helper is enough: a spline `ρ(u)` fitted to
  `|q|` and admitted by `q·q − ρ²`. Then the distance is
  `ρ cos α − h sin α` and the normal `(q/ρ) cos α − a sin α`, which is
  rational, so the channels carry `ρ` as a weight. The second derivative
  is at most `cos α/|q|`. The spine must stay on the nappe that the
  description means.
- **A torus.** The signed distance is `|(|q| − R, h)| − r`. The same
  helper for `|q|` leaves a circle in `(ρ − R, h)`, read as the cylinder's
  is. The normal is `((ρ − R)(q/ρ), h)/D`. The second derivative is at
  most the larger of one over the distance to the tube's centre line and
  one over the distance to the axis.
- **Both, for a chamfer**: `Support::one_foot_each_side` proves that a
  circle of the setback's radius about a point of the edge meets the
  support once on each side. The proof is for a plane section of a
  cylinder or a sphere, and each of these needs its own.
- **A spindle, a net and a fitted surface.** A spindle is a torus with the
  other sign inside. A net has no distance in closed form: the certificate
  would carry the foot curve on it as one more spline to find again and
  admit.
