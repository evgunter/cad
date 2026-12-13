---
id: an-iso-arcs-moving-coordinate-is-read-as-affine-in-its-parameter
kind: issue
title: affine_line admits an iso arc and a curveless use as affine in the edge's parameter, but an IsoArc's moving coordinate is transcendental, so iso_params' two-point fit can be wrong on a spline face's side
status: closed
opened: 2026-12-13
priority: P1
cost: M
branch: embedsmooth/iso-arc
pr: 9133
closed: 2026-12-13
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

## 2026-12-13: traced, unreachable, closed by refusing a use with no row

**The trace: neither caller can certify on an arc rim.** Both callers
of `iso_params`, `present_chart`'s side arm and the corner reading's
side, hand it to `Along::over`. That calls it only on a whole side
(`Along::of`), and a whole side needs an analytic surface: a plane,
cylinder, cone, sphere, torus or spindle, never `Surface::Nurbs` or
`Surface::Approx`. An `IsoLine` or `IsoArc` row certifies only on a
spline chart: check 1 of `run_iso_checks` and of `run_iso_arc_checks`
refuses `UnsupportedChart` wherever `Surface::spline_chart` is `None`.
`PcurveCache` is built only through its certifying doors, and a face's
re-chart onto another surface drops its rows
(`Body::set_face_surface`). So an analytic face's coordinate-line uses
carry harmonic rows. Their `curve` is present, and the cosine and sine
check ran on every one. `run_params`' chart branch is reached from a
torus parallel only (PR 9115's review, point 1). The review's premise
was that the side arm serves `Surface::Nurbs`. It does, but there the
side is never whole, so its parameters are never read.

**Had it been reached, it would have certified wrongly.** In the pin
below, the two-point fit reads the side over `u ∈ (0.2, 0.3)` as
`t ∈ (0.314, 0.471)`. The true parameters are `(0.298, 0.457)`. The
fit falls short at the low end. `under_graph` asks for the parameters
to lie inside the piece, so that is the unsound direction.

**The fix.** `affine_line` now admits only a harmonic row whose moving
channel has no cosine or sine term. That is decided from the row's
kind, and a use with no row is refused. Production loses nothing.
Six `injective` rows had built cylinder and torus coordinate lines
with no row, which no body stores. Their fixtures, `rim_corner`'s rim
and `parallel`, now carry the harmonic row the body stores
(`u = t`, `v` held).

**Pinned** by `an_arc_rims_side_reads_no_parameters`. A real
`Pcurve::IsoArc` is read into a use through `clearance::chart_use`
(an iso image with no row). The row checks that neither `iso_params`
nor `run_params` reads it. It is red under the old fail-open body,
which reads `Some((0.314, 0.471))` (local mutation run).

