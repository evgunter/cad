---
id: an-iso-arcs-moving-coordinate-is-read-as-affine-in-its-parameter
kind: issue
title: affine_line admits an iso arc and a curveless use as affine in the edge's parameter, but an IsoArc's moving coordinate is transcendental, so iso_params' two-point fit can be wrong on a spline face's side
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
---


## Finding

From the review of PR 9115 (`embedsmooth/tie-bar`, 2026-12-13), read
from the code, not run on a body.

`affine_line` (`crates/topo/src/injective.rs`, beside `iso_params`)
admits a rim's one use as a coordinate line whose moving coordinate is
affine in the edge's parameter where it is an iso with no chart curve,
or a harmonic with no cosine or sine term on its moving channel. Its
doc and `iso_params`' say an iso *arc* is affine too. It is not:
`Pcurve::IsoArc`'s moving coordinate is a transcendental function of
the arc's parameter (`crates/geom-brep/src/pcurve_cache.rs:574-606`),
and an arc rim never carries a chart curve
(`crates/topo/src/clearance.rs:5235`), so the curveless branch passes it.

`run_params` cannot reach such a rim (its chart branch is reached only
from `run_from_line`, a torus parallel's `Reflex::OneRun`). `iso_params`
can: `present_chart`'s side arm (`injective.rs:5826`) and
`Along::over` (`:12286`) run on spline faces, where a two-point fit of
the image's moving coordinate to the edge's span then reads a side's
parameters off the true ones.

## Owed

Trace whether a wrong fit can certify (a side's parameters reaching
less of the edge than the side holds) or only refuse, at both callers.
Then either exclude an iso arc in `affine_line`, or read its parameters
by inverting the arc's own map, and pin it with a row on a spline face
bounded by an iso arc. Correct the two docs either way.
