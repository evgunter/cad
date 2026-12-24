---
id: a-circle-between-two-cornered-sections-takes-cuts-from-both
kind: issue
title: A loft refuses a whole circle between two cornered sections; relaying both neighbours' facing points onto it needs a coincidence decision under the band
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P3
cost: M
---


Filed by UX from the loft design fork (PR 9154, the `[ev]` PR that
states how a whole circle corresponds to a cornered neighbour). That
fork's clause cuts a whole circle at the points facing its
neighbour's vertices. It refuses a circle that has cornered sections
on **both** sides (a waisted loft: rectangle, circle, rectangle),
because a correct build needs a decision the fork did not make. This
row holds that decision for when a drive asks for it.

**What a build would do ("relay").** Cut the circle at the union of
both neighbours' facing points. Then cut each cornered section's
sides at the points relayed from the far section, so all three
sections carry the same number of segments and pair by index.

**Why it is not built in the first version.** The designers agreed on
this, though none of them ran it:

- The union keeps points that are equal as reals but come out ulps
  apart in `f64`. Take a rectangle, a circle, then the same rectangle
  spun 90°. The two sets of facing points meet in exact arithmetic,
  but they are reached through different placements, so they land
  ulps apart. The circle then carries a near-zero arc, and each
  corner a near-zero wall beside it. A 0.01° spin gives slivers
  rather than hairlines.
- `segment_curve` certifies only that a sweep is non-zero, so such an
  arc is expected to build as a sliver face, not to refuse.
- This is the same class as
  `skin-union-mints-a-hairline-span-from-knots-an-ulp-apart` (this
  program), where `union_refinements`
  (`crates/geom-core/src/spline/algebra.rs:1181`) merges knots only on
  exact `f64` identity. That row was unsure whether a real loft reaches
  the class. Relay reaches it by construction.

**What a sound build needs.** Decide under the band whether two cut
points are one joint, for each pair of relayed points and against
each section's own corners. A decided coincidence is written as one
point. That is the pattern the stacking door already uses for pinned
corners: `pin_strips`, `crates/sweep/src/skin.rs:1922`. Where the
order is undecided, refuse with a typed error naming the two points.

**Today's lever** (the refusal names it): write the circle as
`circle_split(n, φ)`. Its written cuts pair by index with both
neighbours. The refusal's account says that the phase twists the body
and that a non-square rectangle shears it. A second lever: build the
loft as two lofts (rectangle to circle, circle to rectangle) and union
them. That is a case to drive once the boundary-row graft certifies.

**Scope.** Only the case of a run of whole circles with cornered
sections on both sides refuses. A circle at either end of the stack,
or a run of circles with cornered sections on one side only, takes
its facing points from that one neighbour and builds. Widening is
additive: no body that builds today moves.

## Closed (2026-12-24, tracker clean-up): moot

The design this row extends was rejected. The one Ev approved (PR 9154, 2026-12-22; `crates/sweep/README.md`, "A loft's correspondence is written on the loft") cuts a circle at no neighbour's facing points: the loft states its match, and a `struts` match runs through every section. No cut is relayed, so there is no coincidence of relayed cuts to decide. Whether two sides are parallel under the band is `wrap`'s, in `a-wrapped-loft-needs-walls-whose-rim-is-one-point`.
