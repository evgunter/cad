---
id: four-margins-less-a-band-do-not-scale-with-the-model
kind: issue
title: Four readings record a distance less a band and hold it against the band again, so their margins do not scale with the model
status: open
opened: 2026-12-24
priority: P4
cost: E
---

The probe-feature twins (`ray_wall_margin_twins`, `rim_dim_boolean_twins`) read
each margin at two scales and ask that it scale with the model. A distance *less
a band's width* does not, near the band: the ray-wall row went red on one
(`Round::clear_of`, mended in PR 10831 by deciding the distance itself on
`Band::padded`).

By a text search, and not run, these record the same shape:

- `RuledRegionRead::SplineNappe` (`rises_onto`, `crates/topo/src/ruled_region.rs`);
- `EdgeFacePose::Clearance` (`crates/geom-brep/src/curve_face/pose.rs`);
- the cone's bounded medial distance
  (`crates/geom-brep/src/curve_face/carrier_distance.rs`; which band its caller
  uses was not followed);
- `EdgePairPose::Parallel` (`crates/geom-brep/src/curve_pair/pose.rs`), noted in
  `main-red-the-boolean-twins-row-reads-a-search-stepped-in-the-band-as-off-scale`.

The search cannot see a band subtracted under another name, or in a helper.
No verdict is wrong: a twin that fires one near its threshold goes red.

## One of them fires (2026-12-29)

`ray_wall_margin_twins::the_wall_arms_margins_scale_linearly_with_the_model` is
red in main's nightly of 2026-12-29 (run 52457101177, `ea04d42367`, the suite
under `--all-features`): `EdgeFacePose::Clearance`, 16 pairs off, 1.435e-5 for
one, and `EdgeFacePose::AxisParallel`, 16 pairs off, 4.677e-6 for one. The first
is the second reading listed above. The other is not on the list, and its cause
was not looked for.
