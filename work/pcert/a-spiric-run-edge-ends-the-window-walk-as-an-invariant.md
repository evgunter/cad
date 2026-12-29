---
id: a-spiric-run-edge-ends-the-window-walk-as-an-invariant
kind: issue
title: A spiric run edge ends the window walk as SectionInvariant, though it is the torus's own curve and only the walk's lane for it is unwritten
status: closed
opened: 2026-10-25
closed: 2026-12-26
priority: P2
cost: M
---


Filed by PCERT unit E1 (`pcert/lane-choices`), from the orchestrator's Q11 on PR #5500.

## What

`crates/topo/src/chord_join.rs`, `face_azimuth_images`: each run edge's image comes from `chart_pcurve_over`, and its azimuth extent is read with `chart_azimuth_range`, which is `Pcurve::closed_form_span_box` (`crates/geom-brep/src/pcurve_cache.rs`). That box exists only for `Harmonic` and `FocalSection`. When it is `None`, the walk reads the image kind:

- **`Projected` or `General`** (a circle's lane choice on a sphere, or a spline's only image): `SplitJoinError::RunImageNotYet`, which ends lever-only "not yet".
- **Every other image**: `SplitJoinError::SectionInvariant` ("curved-section invariant"). The only such image `chart_pcurve_over` returns is a spiric carrier's exact `Pcurve::Spiric`: a torus wall's plane section, on the torus or on the plane cap.

A spiric edge is one of the chart's own curves, imaged exactly, so nothing about it breaks an invariant. The window walk's lane for it (a certified azimuth box of the spiric image over a span) is just not written. Ending that as `SectionInvariant` names a kernel break where there is a capability gap, which is the same category error D3's lane-choice clause removes for class readings.

## Done when

Either:
- the walk reads a spiric image's azimuth extent, from a certified span box of `Pcurve::Spiric`, and a torus face bounded by a plane section divides again; or
- until then, a spiric run edge refuses as a capability gap that ends "not yet", with its own variant or with `RunImageNotYet` re-worded so it does not claim the edge is "none of its own curves".

Either way, a row cuts a torus twice through one wall face and pins the outcome at `f64` and at `Interval`.

## Read 2026-12-26 (nothing run)

The walk this row cites is gone: neither `face_azimuth_images` nor
`chart_azimuth_range` is in `crates/`. Its successor,
`chord_join::chart_island_region`, refuses every face but a cylinder before
it lifts a run (`ring_island_unread`), and its docs send a sphere, a cone
and a torus face to `path_island_winding`, which winds without a chart. So
a spiric run edge on a torus wall likely no longer asks for an azimuth box,
and the ending in the title is not reached that way.

`Pcurve::closed_form_span_box` still answers `None` for `Pcurve::Spiric`.
What is left to check is the second half of "Done when": whether a row cuts
a torus twice through one wall face at `f64` and `Interval`. That was not
searched for. If one does, or once one is added, this row looks done.

## Closed

Second read 2026-12-26 (nothing run). The first "Done when" is met by
another reading: `ChordJoiner::rehome_rings` and `IslandClosing::Quadric`
in `boolean/join.rs` send a torus face to `path_ring_side` and
`path_island_winding`, and `quadric_loop_arc` reads a `Curve3::Spiric` run
edge there through `Quadric::torus_spiric_arc`. No azimuth box is asked, and
`chart_island_region` refuses a torus as `RingIslandUnread`, not as an invariant.
The row asked for is `a_torus_cut_off_its_axis_holds_across_its_spiric_caps`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`): one plane cuts
each torus half in arcs of two ovals (four spiric edges counted at `f64`), and
the body is pinned to hold at `f64` and at `Interval`.
