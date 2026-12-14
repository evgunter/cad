---
id: same-content-means-by-value-on-a-curve-and-by-address-on-a-surface
kind: issue
title: same_content means by value on a curve and by address on a surface
status: dispatched
opened: 2026-12-14
priority: P3
cost: E
branch: boxfinish/one-home-tails
---


Found by BOXFINISH's approx-slot unit (PR 9197).

`NurbsCurve3::same_content` (`crates/geom/src/curves/nurbs.rs:623`) compares a curve's knots, weights and coefficients by value. `Surface::same_content_by` (`crates/geom/src/surfaces.rs:382`) answers Approx and Nurbs by `Arc::ptr_eq`, i.e. by address. The PR named the new by-value surface compares `same_values` so that they would not collide, but the curve's name still means the other thing. Its address answer is load-bearing for PR 7193's support compares and `copy_out`'s sharing.

**What to do:** give each meaning one name across curves and surfaces. Rename the curve's compare to `same_values`, or name the surface's address compare for what it is.
