---
id: the-singularity-pass-refuses-boundary-carriers-its-meeting-reader-reads
kind: issue
title: the singularity pass refuses a face bounded by an ellipse or a spline, a limit of the meeting reader it no longer has
status: closed
opened: 2026-11-18
closed: 2026-12-26
pr: 11714
priority: P0
cost: M
branch: importgate/conic-cut-cones
---


Found by `importgate/singularity-meet`, which moved the pass's meetings
onto `geom_brep::curve_pair::meet`.

## What

`crates/step-import/src/normalize/singularity.rs`, `require_read_carriers`,
refuses a sphere or cone face holding its pole or apex unless every
boundary carrier is a line or a circle (`foreign_carrier`: the
normalization "cuts only faces bounded by lines and circles, and does
not yet cut this one"). That limit was the pass's own crossing reader's.
`first_hit` now reads each meridian against the boundary through
`curve_pair::meet`, whose table reads ellipse pairs in closed form and
spline and spiric pairs by the certified walk, so the gate is now only
the pass's scope.

Pinned on the refusal today:
`crates/step-import/tests/review_pole_vertex_probes.rs`,
`an_obliquely_cut_open_cascade_cone_refuses_typed` (an Open CASCADE cone
cut by an oblique plane: an ellipse rim).

## Fix

Lift the gate where the rest of the disposition holds for the carrier:
`split_at_point` re-derives a split edge's interval through
`crate::geometry::endpoint_params`, and `mint_spoke` and `cut` take the
landing as a vertex, so each needs reading for an ellipse or spline edge
before the refusal goes. Re-pin the oblique cone on what it imports.

- 2026-11-25 — from `lathe/import-wrap-tip` (LATHE): the pinned row no longer pins this refusal. Open CASCADE's oblique cone states its apex as the tip of its seam, the wrap tip, which import now adopts as stated; it imports and is re-pinned as `an_obliquely_cut_open_cascade_cone_imports_as_stated`. The gate itself is unchanged and still refuses a face holding its pole or apex inside an ellipse or spline boundary. No committed row reaches that gate now; the cone with no seam is the witness to build. `cut` has gone: the interior disposition now `splice`s one wrap edge in.

## Merged from `an-obliquely-cut-cone-with-an-ellipse-rim-refuses-at-import` (2026-12-24)

Beside `require_read_carriers`, `scan` refuses an apex placed inside an ellipse edge (`InsideEdge`, on a carrier the pass does not cut). Lift both together. The parameter on an ellipse is `param_at`'s eccentric anomaly, by the convention `geometry::endpoint_params` derives, and a closed-form foot on it belongs in the kernel's `foot`, beside the line's and the circle's. The witness to build is a cone with no seam, cut by an oblique plane.

- 2026-12-24 — from `shell/open-conic` (SHELL): **the witness is an
  ordinary part now.** The Boolean cuts a cone in a hyperbola or a
  parabola, stored as a spline, and STEP writes the body; none reads back.
  A cone, a frustum and a hex nut's chamfer cut so refuse in every op, and
  the same bodies cut in ellipses or line pairs come back. Three sentences
  meet them:
  - this gate's, "a sphere or cone face holding its pole or apex, bounded
    by an edge on a carrier other than a line or a circle". Its first half
    is not true of every face it is said of: a frustum's wall holds no
    apex. The pass has not placed the apex when it says so; it refuses on
    the carrier before reading the face.
  - "a sphere or cone face whose boundary's winding about the surface axis
    its own geometry cannot state through the chart inverse";
  - "a built spline carrier whose end does not project onto it"
    (`crates/step-import/src/build.rs`, `spline_end_param`), for a
    parabola on a frustum.
- 2026-12-26 — from `shell/open-conic-split` (SHELL): a split does the same,
  and some of the bodies read back now: the two halves of a frustum split
  along a parabola do. Split along a hyperbola, both halves of a frustum
  refuse at this gate; of a whole cone one half does, and the other refuses
  at the winding sentence above.
  `crates/step-import/tests/a_cone_split_along_an_open_conic_reads_back.rs`
  asks read-back of the parabola's halves alone, by `comes_back`; a fix here
  turns the others on.
- 2026-12-26 — from the review of `shell/open-conic-split`, not traced: some
  parabola halves of *drilled* frusta do not read back either, and nothing
  shows that the arc is why. With a bore along `y`, four cuts stop at a bore
  rim's circle written between two copies of one point, where the plane
  touches the rim. With one or two bores along `z`, four stop at "an edge
  whose printed curve runs against its own ends" or at the winding. The
  other sixteen parabola cuts of these bodies read back, and so do all their
  closed cuts.

## Resolution

The gates on the carrier's kind are gone (`require_read_carriers`, and
`scan`'s on an apex inside an ellipse). What refuses now is an edge whose
distance from the pole or apex does not settle (`unsettled_edge`), or whose
spline states no finite speed bound to read one by (`unmetered_edge`).

- An edge is split at the pole on whatever carrier it lies on, and the wrap
  tip is looked for along any carrier by the kernel's own search
  (`geom::NearestOn`).
- An apex or pole beside a rational spline is read by a speed bound that is
  proved at `f64` (`geom::carrier_speed::ProvedSpeed`), at import and by
  tier 3 at rest, where such a cone or sphere face passed unread. A spline
  wall's collapsed side stays exempt
  (`a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt`).
- A parabola on a cone refused for a second reason: its edge's end stands a
  rounding off the spline's knot at the vertex, and the cut left a span of
  no length between them. Import cuts by the kernel's own rule now
  (`geom::NurbsCurve3::cut_to`), which the Boolean's joins cut by too.

Witnesses: `crates/step-import/tests/conic_cut_cones_read_back.rs` (a hex
nut, a hex bolt, a pencil's point, and cones and frusta cut in a hyperbola,
a parabola and an ellipse, with a seam to the apex and without),
`a_cone_split_along_an_open_conic_reads_back.rs` (both halves of a frustum
split along each open conic), and
`a_pole_inside_an_edge` in `normalize/singularity.rs`.

What is left of its second sentence ("whose boundary's winding ... cannot
state") has two other causes, each with a row: a hyperbola's edge that a
second Boolean cuts again is written on its whole curve and read back over
all of it (`a-result-with-a-marched-edge-does-not-re-import-from-our-own-step`),
and at the least ε a cut within tens of nanometres of the apex
(`a-cone-cut-within-tens-of-nanometres-of-its-apex-refuses-to-read-back-at-the-least-eps`).
