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
- `pcurve_cache::closed_bound::focal_residual` (its `#[expect]` names this row; added by `conic/chart-focal`) reads a cone section's `FocalSection` slant (`Channel::Along`) the same way, through `Channel::coefficients`, for the closed-image bound. Check 4 for that image is read from the stored point (`focal_cone_vertex_envelope`); this lane is not, so a section whose centre lies far off its arc is read here at the centre's rounding.
- `pcurve_cache::conic_miss` reads a conic through `carrier_harmonic` for its distance from an elliptic cylinder, for the edge certificate as well as the chart image (`elliptic_wall::distance_range` takes the lesser of it and the bound read from the stored point). A section held far from its centre is under-read there by the centre's rounding.

No production arc-held ellipse meets a cylinder, sphere or torus chart today, so no verdict is measured wrong. The reason it holds: the one production mint of an arc-held ellipse is `plane_cone_section` (`intersect.rs`, `Curve3::ellipse_anchored`; `Ellipse::anchored` is disallowed in production by `clippy.toml`), an edge's chart images are minted only on the faces it bounds, and a plane×cone section bounds only that plane's and that cone's faces; a map of the edge keeps its placement and maps the faces with it. Nothing guards it beyond that: a second arc-held mint (the general-anchor row, `a-section-conic-is-anchored-at-a-general-point-of-its-arc`) on a curve that bounds a cylinder, sphere or torus face would carry `u·a` of centre rounding into these envelopes, so that row reads this one first.

To do: hold an oblique section's axial channel as `Channel::Along` on the cylinder (with the rim case's constant read as a height, not the centre's), restate the periodic lemma's `Centre` and `Drift` terms from the conic's position, and give `Trig` a free channel about a parameter of the span built from the polynomial's jets.

**A refusal is measured (2026-12-23).** A plane nearly along a cylinder's axis cuts an ellipse whose height on the cylinder is read up to 2.1e-9 m wide at a semi-axis of 9.5e5 m, and the embedding question then cannot place its ends within ε = 1e-9. Such ends stop the question on a trial tree of `embedgate/gate`, on the bodies of `section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation`; main's gate does not ask it yet. The measurements are in `work/embedgate/a-long-ellipses-image-is-read-too-wide-for-the-embedding-question-to-place-its-end.md`, with the cutting plane's image, wider still.
