---
id: the-winding-read-charges-its-normal-at-the-corners-distance-from-the-origin
kind: issue
title: The winding read charges a triangle's normal at its corners' distance from the origin, and deleting the charge leaves a sliver's winding to rounding
status: open
opened: 2026-12-11
priority: P2
cost: M
design: true
parent: site-rounding-charges-owed-a-re-posing
---


Found by U12 (`oneround/mesh-cert`), which retired the certificate's
rounding allowance and left this charge in place: deleting it leaves a
formula ill conditioned at a pose the mesher can emit, and both ways of
deciding that pose rewrite `crates/mesh/README.md` `[mesh.winding]`.

## The sites

- `mesh::validate::resolved_normal` (validate.rs): a triangle is
  resolved where `|(b − a) × (c − a)|` exceeds
  `rounding_allowance(coordinate_scale(tri)) · longest`, that is
  `ROUNDING_ULPS · u · max|corner| · longest`. `normal_rounding` and
  `normal_bound` are its two factors; `folded` holds each corner's dot
  with the face's outward normal above `normal_bound`.
- `mesh::join::landing` (join.rs): a split point is a held vertex
  where it lies within `rounding_allowance(coordinate_scale(..))` of it
  (the stray-vertex test), and an apex where the winding read cannot
  wind a half the split makes.
- `mesh::lens` (`rounding`, and the lens region's `rounding_allowance(1.0)`
  read at its points' coordinate scale): the chord lens, landed on main
  after this row was opened, reads the same charge to hold a point within
  a chord's sagitta "plus rounding".
- `ROUNDING_ULPS`, `rounding_allowance` and `coordinate_scale` live in
  `mesh::validate` for these; `validate.rs` is the gate's
  `prod 1 re-pose` row for them. `TessellateError::UnresolvedWinding`'s
  message prints `ROUNDING_ULPS`.

## A correction to the re-posing census

The census (`analysis/oneround/reposing-census/units.md`, U12) read the
re-posing as "the normal's cross product is read from edge differences,
which round at `|b − a|`". It already is: `(b − a).cross(c − a)`. What is
sized at `|corner|` is only the charge. Re-sizing it to the edges
(`c · u · longest²`) is a new `f64` charge, which the run-owns-rounding
rule (Ev, PR 6329 and PR 8299) does not allow.

## The pose

With no charge, the winding is the sign of a cross product of two
sides. Its rounding is a few `u · longest²`, so a triangle whose height
over its longest side is at that side's rounding (`h ≲ u · L`; with `L`
inside the 1 km box, `h ≲ 2e-13 m`) has a normal whose direction is
rounding's, and so has `folded`'s dot sign. Geometrically the triangle
is degenerate at the band: a height far below ε.

## What `[mesh.winding]` promises, in its own words

`[mesh.winding]`: "Every triangle's winding is outward and resolved
above the rounding of its own positions. A normal computed from the
stored corners points the way its face does, and would not flip if each
coordinate moved by its evaluation rounding. Shape is not otherwise
promised: a triangle may be thin, and it may be small beside ε." Its
bullets: "One definition. A triangle is resolved when its cross product
exceeds `validate::rounding_allowance` at its coordinate scale times its
longest side"; "No ε is read. The mesh stays a function of (body, δ), as
`[tolerance.chordal]` rules"; "The allowance scales with the
coordinates, so the verdict on a triangle at the edge of resolution
depends on where its body sits."

## Measured on the meshes the mesher emits

U12's battery (revolved cylinders, cones, cones to an apex, balls, tori
and rods of 1000 radii, 1 mm to 1 m in size, 0 to 900 m from the origin
on two axes, at δ from 5e-2 to 1e-6 of their size and at the n-gon δ,
504 rows at each of ε = 1e-9 and 1e-12):

- the least height over longest side of any emitted triangle is
  2.83e-6 (the rod of radius 1e-5 m at δ = 1e-11, a walked wall);
- the least ratio of a triangle's cross product to today's charge is
  17.7, on that rod 900 m out (31.8 at 500 m, 159 at 100 m): an emitted
  triangle within 100 times the charge. Every body at the origin reads
  above 1e6 times it.

## Merged from `the-winding-verdicts-scale-reads-corner-norms-not-what-an-evaluation-rounds-at` (2026-12-24, tracker clean-up)

If a charge stays, two things stand between it and the sentence "would not flip if each coordinate moved by its evaluation rounding":

- **The margin.** A triangle at 1.05 allowances flips under a move of ±1 allowance per coordinate, so the measure leaves about half an allowance each. Resolved triangles never flipped under ±4 ulps per coordinate. No text says how many ulps the evaluation rounding is.
- **The scale drops the anchor.** `coordinate_scale` takes the corners alone, where `cert::position_scale` also takes the chart's anchor. A point evaluated as centre plus offset rounds at the centre's magnitude, so a surface centred far out whose face passes near the origin is under-charged. Not measured: no body of the suite is built so.

Then either the definition carries the anchor, which `check_winding` cannot read from a bare mesh, or the sentence is re-worded.
