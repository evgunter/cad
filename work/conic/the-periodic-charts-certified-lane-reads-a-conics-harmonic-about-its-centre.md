---
id: the-periodic-charts-certified-lane-reads-a-conics-harmonic-about-its-centre
kind: issue
title: The periodic charts' certified lane and the stated image's closed bound read a conic's harmonic about its centre
status: open
opened: 2026-12-13
priority: P2
cost: H
---


Filed by `conic/chart-image`. That unit states a conic's PLANE chart image from the point it stores (`geom_brep::Channel::Along`, check 4's `plane_along_envelope`), and the cone's incidence read from its height polynomial's extremes (`cone_conic_incidence`). Two readers still take a conic's harmonic about its centre:

- `pcurve_cache::carrier_harmonic` (`crates/geom-brep/src/pcurve_cache.rs`, its `#[expect]` names this row) forms `c + a·cos t + b·sin t` with `c` the conic's centre (`Conic::frame`, derived on an arc-held ellipse). Its consumers: the cylinder arm of `derive_class_zero` (an oblique section's axial channel is a `Channel::Free` about the centre), the sphere and torus arms (circles, whose centre is stored), check 4's periodic lemma (`periodic_envelope_shown`, `incidence`, `fidelity`), and `closed_bound::harmonic_residual`.
- `pcurve_cache::closed_bound::read` (`crates/geom-brep/src/pcurve_cache/closed_bound.rs`, its `#[expect]` names this row) reads a stated image's conic channel through the gated `Channel::coefficients`, because the `Trig` family is centre-form.

No production arc-held ellipse meets a cylinder, sphere or torus chart today (only `plane_cone_section` mints one, on its plane and its cone), so no verdict is measured wrong; an arc-held conic on these charts would carry `u·a` of centre rounding into the envelope.

To do: hold an oblique section's axial channel as `Channel::Along` on the cylinder (with the rim case's constant read as a height, not the centre's), restate the periodic lemma's `Centre` and `Drift` terms from the conic's position, and give `Trig` a free channel about a parameter of the span built from the polynomial's jets.
