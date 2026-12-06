---
id: the-gauge-squares-a-zero-straddling-coordinate-by-a-product-so-a-box-station-near-an-ellipses-centre-reads-trv
kind: issue
title: the ellipse gauge squares its foot coordinates by a product, so at a box scalar a station whose foot is near the centre reads a Trv distance and a face's far run is dropped
status: closed
opened: 2026-12-06
closed: 2026-12-06
pr: 8394
---


Found by `embed/near-run` (2026-12-06) on its merge of `embed/conic-run`
at `fc31c606df`, which adds the gauge (`geom_brep::extent`'s `Gauge`,
read by `Locus::Pieces` for every station of a face's far run from an
ellipse edge).

`Gauge::distance_below` reads the gauge as `(s * s + t * t).sqrt()`. At
`Interval`, a coordinate whose enclosure straddles zero (a station whose
foot is at the ellipse's centre) squares by a product of two enclosures,
which does not know they are one variable: `[-1e-13, 1e-13]` times
itself is `[-1e-26, 1e-26]`. The `sqrt` of an enclosure that dips below
zero is decorated `Trv`, and so is the distance. `Vec3::norm_squared`
squares by `powi(2)` for exactly this reason (its docs).

Measured, gate profile, ε `1e-9`:
- a scratch row: the gauge of an ellipse of semi-axes 1 and 0.6, in a
  generic pose, read at its own centre at `Interval`, gives
  `[0.59999999999973, 0.60000000000024]` decorated `Trv`;
- `sweep::all self_intersection_proves_injectivity::a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose`
  refuses at `Interval` in all five poses,
  `Uncertified { 8v3, 11v3, Edge(23v1), Departure }`: face `11v3`'s far
  run from edge `23v1` arrives as `[0.99999999999990, 1.00000000000035]`
  `Trv` (the gauge read `[0.99999999999964, 1.00000000000035]` `Trv` at
  that station, the pieces `Def`), `injective::Facts::of`'s crossing
  drops it, and the pair has no run. With the gauge left out of the far
  locus the row passes, all poses at both scalars, in 5.5 s (main
  5.2 s).

The fix is `s.powi(2) + t.powi(2)`. The near run's own piece form
(`Gauge::piece_below`) squares by `powi` already. No `Interval` row of
the gauge reads a station near the centre.

## Closed

2026-12-06: fixed on `embed/conic-run` (`a75793b806`, the gauge squares
by `powi(2)`) before PR 8394 landed; pinned by
`extent::tests::a_box_about_the_ellipses_centre_reads_a_certified_enclosure`
(red under the `x * x` mutant). On `embed/near-run` merged with main the
rounded cylinder passes at `Interval`, every pose, in 5.96 s (gate
profile).
