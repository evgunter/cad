---
id: a-cones-posed-pair-charges-its-ulp-by-hand
kind: issue
title: A cone's running sine and cosine charge their ulp by hand
status: open
opened: 2026-12-25
priority: P3
cost: E
---


`geom::ConeSlope::running_sin_cos` (`crates/geom/src/surfaces/cone_slope.rs`)
charges the sine and the cosine `2u` each, by hand, under three
`bare-rounding: re-pose` marks, and `conic_cone_residual`
(`crates/geom-brep/src/implicit.rs`) takes the stored slope as exact
under a fourth. They came with the cone's stored slope (PR 10890), in the
place of the marks that charged the half-angle's sine and cosine.

The pair is read by a posed door, `Real::slope_sin_cos`, whose contract is
an ulp. So nothing here is ill-conditioned: what is owed is a way for a
posed door to hand its own contract to `Rounded`, so that no caller states
the ulp again.

**Done** when `Rounded` takes the pair from the door with its bound, and
the marks are gone.
