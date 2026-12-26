---
id: a-sliver-cut-along-a-generator-is-enclosed-to-its-ellipses-size
kind: issue
title: A sliver of a cone cut along a generator is enclosed only to its ellipse's size
status: open
opened: 2026-12-24
priority: P3
cost: M
---


`props::cone_shape`'s `ellipse_near`
(`crates/geom-brep/src/props/cone_shape.rs`) widens an enclosed ellipse
arc by how far its two readings of a slant can part. That bound has a
floor: a few to some forty times `K/(sin α cos α)`, where `K` is at least
`Ĝ`, the sum of the sizes of the coefficients of `ρ²cos²α − z²sin²α`
along the arc. Each coefficient is a difference that cancels, so at
`Interval` its enclosure is an ulp or so of the ellipse's size squared,
however near its cone the ellipse is stored.

## Measured

A sector of 4.5 rad at half angle 0.5 or 1.2, cut by a plane that rises
by 1e-6 to 1e-12 less than a generator, is a sliver of 3e-3 to 3e-6 m² of
a metre-long ellipse (`a_cone_face_reads_no_datum_at_a_lever.rs`). At home
its `Interval` flux is some 7e-15 to 8e-14 m³ wide, which is 1e-11 to 2e-8
of its area. Its `f64` reading misses by under 5e-16 of its area.

Every enclosure holds its reference, and a face of the ellipse's own size
is not widened to speak of, so nothing is known to be decided wrongly by
it: P3.

## Where a cure might be

The coefficients read from exact expansions where the record's points,
axis and semi-axes are stated ones, as `geom_core::exact` reads a foot:
`Ĝ` would then be the record's own offset from its cone. That reaches a
face at home. A placed one's axis is an enclosure an ulp wide
(`work/nearpoint/a-placed-ellipse-cuts-interval-area-is-an-ulp-of-its-axis-at-the-apexs-distance.md`),
and would need that row's reading at the inputs' middles too.
