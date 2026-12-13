---
id: two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there
kind: issue
title: Two spline walls meeting tangent along a smooth edge (a split revolution's meridian or knot line) refuse Uncertified on the departure arm at that edge
status: dispatched
opened: 2026-12-10
priority: P2
cost: M
refs: [a-revolved-spline-walls-pole-may-read-as-a-loose-vertex-in-the-departure-arm, no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth, the-second-order-arm-certifies-a-declared-wedge-0-edge, a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
---

## Finding

Found by EMBEDSMOOTH's lane spline-pole (branch
`embedsmooth/spline-pole`), on the dome of
`crates/step-import/tests/fixtures/spline-pole/dome.step`: a full
revolution of a cubic profile ending on the axis, stated as two rational
B-spline half-bands. Import splits each half-band at its double knot
(`FaceSplitAtC0Knot`), so the wall is four spline quarters. Each pair
of quarters that shares an edge meets tangent along it: two quarters
across a meridian are one smooth surface of revolution stated twice, and
two quarters across a knot line are one net cut at a knot where it is
smooth.

Asked as two scopes (`Sweep::run` with each quarter its own window,
strict bound, 4,096 pairs), each of the four edge-sharing pairs refuses
`Uncertified { shared: Edge(_), arm: Departure }` after 209 splits. The
two pairs that share only the pole hold.
`a_spline_walls_pole_is_read_where_its_half_bands_meet::a_spline_domes_quarters_part_at_their_pole`
(`crates/step-import/tests/`) pins the refusal. That pin turns when this
row is fixed.

The likely shape is the tangent-seam class already on this slate. No
first-order separator signs either face across a G1 edge, and the
second-order arm reads only an `End` edge
(`the-second-order-arm-certifies-a-declared-wedge-0-edge`) with an
analytic carrier on one side. Not traced: whether tier 3 classes these
edges `Seam`, and which separators the arm tried.

## Why it is not yet visible on a body

The whole dome's question ends first at a quarter against itself at
the pole: `CollapsedChart`, in 323 splits
(`work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`).
This row is the next stop once that self-pair is certified.

## Also left by the collapsed-side fix (2026-12-10)

Two readings PR 8893 did not take, kept here until a lane picks them up:
- **The pole-only pairs at `Interval`.** The dome's two pairs that share
  only the pole were measured holding at `f64` only, on a hosted probe.
  Asking them at `Interval` would show whether the reading holds there
  too.
- **A spline face whose stored end stops short of its collapsed side.**
  `reaching_its_singular_points` refuses such a face, `Structural` for
  the whole face, and `ends_on_collapse` does not run its edges on. One
  point of a net's iso answers for no other, so the strip between the
  stored end and the side is not read off one point, as a sphere's
  parallel is. Reading it needs the strip's image measured whole. No
  fixture stops short: the dome's stored ends reach the bound.
  `injective::presentation_rows::a_spline_face_short_of_its_collapsed_side_is_not_run_on`
  pins the refusal.
