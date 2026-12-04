---
id: a-glued-coaxial-circles-locus-is-a-rounding-close-re-mint-of-the-certified-circle
kind: issue
title: A glued coaxial circle's locus is a rounding-close re-mint of the certified circle, not the circle itself
status: open
opened: 2026-12-01
priority: P3
cost: M
---


Found on PR 7987's review 1 (Q2) and kept by the TANG orchestrator's ruling.

## What

The glue door certifies a coaxial pair's circle (`geom_brep::coaxial_tangent`)
and keeps it as `rim_wedge::Locus::Rim(Rim::of_circle(circle))`
(`crates/topo/src/boolean/mod.rs`, `verify_distinct`). `Rim::of_circle`
(`crates/topo/src/rim_wedge.rs`) reads the circle only through its
readings, because the conic rule forbids reading its centre frame. It
takes the axis, the seam and the radius, and for the centre the point at
zero less the seam times the radius. It then mints a new frame from
those (`Rim::about`). So `GluedPairs::tangent_locus`, which returns
`Locus::curve()` (`Rim::circle()`), hands its readers a circle equal to
the certified one only up to the rounding of that centre, not the circle
the door certified.

No reader is known to misread by it: the difference is a rounding charge
inside the band. But every reader of a glued circle (the crossing
layer's touch read, the cover, the tangent lump, the face–face row) reads
a curve the certificate did not name.

## The two routes

- **`Rim::on_frame(circle.frame(), circle.radius())`.** This holds the
  circle's own frame, so `Rim::circle()` returns it bit for bit
  (`a_rims_circle_keeps_the_frame_the_rim_holds`). The cost: it is a
  production read of `geom::Circle::frame`, which `clippy.toml` disallows.
  It needs an `#[expect]` owed to
  `work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md`,
  as `rim_wedge::rides` has, and it raises `rim_wedge.rs`'s pin in
  `scripts/gates/conic-centre-reads.counts` from 3 to 4, against that
  census's rule that "A pin only falls". That needs a ruling.
- **A `Locus` variant carrying the certified `geom::Circle`.** This reads
  no frame, and `curve()` returns the circle itself. The cost: the 24
  `Locus::Rim` match sites in `topo` (the glue's evidence filter, the
  cover, `record_touch`, the sectors, the rim readers) each have to say
  what the new variant means. The `Rim` arm stays for rims both faces end
  on.

## Owed

A choice between the two, then the change, and a row pinning that
`tangent_locus` returns the certified circle bit for bit.
