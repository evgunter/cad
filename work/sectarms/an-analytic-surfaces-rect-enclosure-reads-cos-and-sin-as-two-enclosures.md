---
id: an-analytic-surfaces-rect-enclosure-reads-cos-and-sin-as-two-enclosures
kind: issue
title: An analytic surface's rect_enclosure reads cos u and sin u as two independent enclosures; no surface cover exists to meet it with
status: open
opened: 2026-12-14
priority: P3
cost: M
---

## Found

Site 9 of `enclosures-read-a-weaker-bound-where-a-stronger-one-exists`,
closed there because the stronger enclosure the audit named does not
exist.

- The analytic arm of `Surface::rect_enclosure`
  (`crates/geom/src/surfaces.rs:1181-1189`) is `Surface::eval` at the
  rectangle's two intervals. On a cylinder, cone or torus whose frame
  is not axis-aligned, each world axis reads `cos u` and `sin u` as two
  independent enclosures summed.
- The audit named `Surface::cover_over` as the stronger reading to meet
  it with. No such function exists: the only `cover_over` is the
  conic curve's (`crates/geom/src/curves/conic.rs:673`, `:915`).
- The curve twin of this gap is measured: a unit circle on a frame
  tilted to `(1, 1, 1)`, over `t ∈ [0.2, 0.9]`, reads 8.6× its true
  range along x through `point_at` alone. Met with the conic's cover it
  reads within 1.05× (`curve_face::spline_face::rows::
  a_tilted_arcs_path_over_a_window_reads_about_its_range`).
- Read by clearance (`crates/topo/src/clearance.rs:5417`),
  `cell_region` (`crates/topo/src/cell_region.rs:156`) and `injective`
  (`crates/topo/src/injective.rs:3178`, `:6404`, `:10296`, `:11864`).

## Done when

- An analytic surface's rectangle is read jointly in `u`, for example
  through a per-kind surface cover. A cylinder's or cone's
  `u`-circle is a conic, so the conic cover is a likely start. That
  reading is met with today's.
- The clearance, `cell_region` and `injective` rows that read a tilted
  analytic face are measured before and after.
