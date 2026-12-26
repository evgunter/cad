---
id: the-certificates-own-classifiers-read-a-tangent-circle-past-the-region-r-tan
kind: issue
title: The certificate's own classifiers read a tangent circle past the region R-tan, for a cone on a sphere's or torus's axis and a plane on a torus's cap the table does not hold
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Filed by the tangent-circle-clear lane (`sectcone/tangent-circle-clear`), beside `a-tangent-circle-listed-whatever-the-region-reads-r-tan-past-it`.

## What

The value's arms now list a tangent circle, and keep its tangency, only where the operation's region is not decided clear of it, so the guard reads a pair the section table holds apart past the region (`ops::pair_verdict` over the held section). A pair the table does not hold (a sweep-only door's) is read by `crates/topo/src/boolean/section_cert.rs` `classify_known` (~910), which reads three of these poses on classifiers of its own that take no region (lines as of main `ffac6a6fd9`, unmoved at main `dff6e10e16`):

- a sphere on a cone's axis: `cone_pair` (~1240, routed at ~939), ahead of the value's arm (~943);
- a torus on a cone's axis: `cone_torus`'s coaxial closed form (~1085; the apart pose is read on the value);
- a plane on a torus's cap: `torus_pair` (~1041, routed at ~932).

Measured on the lane's poses (the guard row `section_cert_tangent_circle_clear_rows`, identity frame, both orders, a region of radius 2 whose centre stands 4 out from the circle): each reads R-tan where the region is clear of the circle, `SectionCertRead::ConeSphereGenerator`, `SectionCertRead::TorusConeOpening` and `PlaneTorusRead::NearTube` respectively.

## Done when

Each of these unheld readings reads a tangent circle the region is decided clear of as apart (W0), by reading the pose on the value or by the same placement test, with a row per pose, both operand orders, at ε 1e-6, 1e-9 and 1e-12.
