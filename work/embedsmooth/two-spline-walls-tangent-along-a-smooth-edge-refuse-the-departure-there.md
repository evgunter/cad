---
id: two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there
kind: issue
title: Two spline walls meeting tangent along a smooth edge (a split revolution's meridian or knot line) refuse Uncertified on the departure arm at that edge
status: closed
opened: 2026-12-10
closed: 2026-12-13
priority: P2
cost: M
pr: 9131
branch: embedsmooth/spline-seam
refs: [a-spline-meridian-coplanar-only-to-rounding-gets-no-plane, a-spline-face-short-of-its-collapsed-side-is-not-run-on, two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator, a-revolved-spline-walls-pole-may-read-as-a-loose-vertex-in-the-departure-arm, no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth, the-second-order-arm-certifies-a-declared-wedge-0-edge, a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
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

Both readings now have rows of their own (2026-12-13):
`a-spline-meridian-coplanar-only-to-rounding-gets-no-plane` and
`a-spline-face-short-of-its-collapsed-side-is-not-run-on`.

Two readings PR 8893 did not take:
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

## 2026-12-13: closed: the meridian's plane parts the quarters

Lane `embedsmooth/spline-seam`, from main `0a692459ed`.

**Re-measure.** PR 8900 did not move this row. On main all four
edge-sharing pairs still refuse `Uncertified { shared: Edge(_), arm:
Departure }` (hosted probe run 49065162529; the pin passes). They now
refuse after 879 splits each, against 209 when this row was filed. PR 8900's
tangent-seam arm never runs on these pairs:
- Tier 3 classes the shared edge `None`, not `Seam`. Check 4 exempts an
  edge beside a spline face by kind (`rest_facts::EdgeClass`).
- Neither quarter has an `implicit_of` carrier.

**Where it stopped.** An instrument run (local, not committed) traced
the pairs. Every refusal is a `Split` at the depth floor beside the
pole, at `v ≈ 1 − 6e-5`, on a pair that sets a quarter's cell along the
meridian (`Zero::Side` on the edge) against the other quarter's cell
that does not reach it (`Zero::None`). They are about 1e-8 m apart.

`planes_through` built no plane: a spline edge is no conic or line.
`graphs_of` built the edge's graph. It signs the cell on the edge, but
`Psi::Graph` has no value, so it never signs the cell off it. The cells
holding the pole are presented as a corner of the meridian and the
collapsed side (`Zero::Corner`). `sign_on` reads such a corner only
under a plane holding its regular side's whole chart line
(`Along::whole`), and a spline's row is never whole.

**Every edge here is a meridian.** The fixture's `u` is degree 2 with a
double knot at `u = 1`, so the knot lines import splits at are meridians
too: the 90° and 270° planes, beside the stated 0° and 180° ones. Each
lies in a plane through the axis, with exactly coplanar control points.

**The fix: no second order, no new separator kind.** A plane through
the meridian separates the two quarters at first order. They leave it
to opposite sides, across the edge, at the rate a surface of revolution
leaves its meridian plane.
- `spline_plane` builds that plane for a shared spline edge where every
  control point is a point and all are decided on one plane exactly (an
  exact expansion of `det(P_a − P₀, P_b − P₀, P_k − P₀)`). The curve is
  an affine combination of its control points, so the plane holds the
  whole curve.
- `present_chart` now marks a corner's regular side `on_edges` by the
  rule a lone side already uses.
- `sign_on` reads that side as zero under a plane listing its edges.
  The collapsed-side sine bound needs `ψ∘Φ` zero along the regular side
  in `R`, and a side its edges cover has that, as a side on its edges
  does.

**Result.** All six pairs hold. Each edge-sharing pair takes 28 splits
(on main they refuse in 879), and each pole-only pair still takes 23.

**Mutation check** (local, every mutant reverted):
- With no plane for a spline edge, the edge pairs refuse `Uncertified
  Departure` at the edge in 879 splits, as on main.
- With the plane but without the corner's side read on its edges, they
  refuse the same way in 539 splits.
- `a_spline_edge_has_a_plane_only_where_its_points_are_one_plane_exactly`
  goes red in each of three cases:
  - the coplanarity test skipped: "a point an ulp off";
  - the span test skipped: "every point on a line";
  - a bracket read by its middle: "a point held as a bracket".

**Left open, filed:**
- `a-spline-meridian-coplanar-only-to-rounding-gets-no-plane`: with
  enclosure-held control points no plane is built.
- `a-spline-face-short-of-its-collapsed-side-is-not-run-on`.
- `two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator`:
  the general case this fixture does not reach, and a design fork.

**Review fixes (PR 9131's dual review, both LAND-WITH-FIXES).** Each fix
below has a row, and each row is red under its local mutant:
- `spline_plane` refuses a coordinate outside `[2⁻³⁰⁰, 2³⁰⁰]`, so no
  product's residual leaves the normal range. Reviewer A's points
  (`1e-170`), which are not coplanar but read as one plane without this,
  now get none.
- Its normal is a unit, so `ψ` is a distance against the band at any
  scale. It read 7.8e5 at a thousand-unit net.
- A corner's side that runs past its edge is not marked on it
  (`a_corners_side_past_its_edge_is_not_on_it`).
- The corner's ε concession is argued at `sign_on`: the region it cannot
  sign hugs both sides, and its image lies within the strip a side
  concedes.
- The dome pin bounds its splits at a hundred.
