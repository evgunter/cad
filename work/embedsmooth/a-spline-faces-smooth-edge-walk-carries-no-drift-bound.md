---
id: a-spline-faces-smooth-edge-walk-carries-no-drift-bound
kind: issue
title: Beside a spline face, check 4 reads its edge's wedge at the stations alone, so it certifies no class, sign or bend over the spans between them
status: review
opened: 2026-12-14
priority: P1
cost: M
pr: 9344
branch: embedsmooth/drift-bound
---


## What

Check 4 reads a spline face's wedge off its chart's jet at each
station (`tier-3-reads-a-spline-faces-wedge-from-its-jet`), but nothing
carries a station's reading across the span to the next one:
`geom_brep::tangent_span_bounds` (`crates/geom-brep/src/tangent.rs`)
has no closed second-fundamental-form bound for a `Nurbs` or `Approx`
surface, so `WedgeWalk::walk_span` (`crates/geom-brep/src/edge_wedge.rs`)
hands the second-order walk `WalkSpan::undrifted()` whenever a face is a
spline, and no bound on the chart's normal over a span of its image
carries the first-order reading (the crease's class and its sign)
either.

The bend is not the only thing lost. A chart can turn its normal
between two stations far enough to change the dihedral's sign, or to
close a crease into a smooth join, while every station reads the same.
Review A of PR 9264 measured one: the tilted D at (θ 0.7, h 0.1,
bulge +1), whose bottom arc edge reads `Crease(Concave)` at every
station and is mixed between the vertex and station 1. Uniform stations
beside a spline face are therefore no certificate of a class, a sign or
a bend for the whole edge.

## Now

The fold certifies nothing from agreeing stations beside a spline face:
a `Crease`, `Seam` or `End` it reads there becomes an escalation at
`geom_brep::WedgeRung::Span` (`WedgeWalk::spanned`,
`crates/geom-brep/src/edge_wedge.rs`). Check 4 reads that as the
pre-PR-9264 posture: the edge `Unmarked`, no class kept, no finding
(`wedge_reading`, `crates/topo/src/validate.rs`). The shared-rim routing
reads it as `RimRouting::ChartUnread`, the Boolean's
`TangencyUnsupported`. What the stations prove still stands: a sign or
class that changes between them refuses (`MixedDihedral`), a lamina
refuses, and an escalation at a station is reported. Witness:
`a_tilted_d_with_a_crease_hidden_between_stations_leaves_that_edge_unmarked`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`).

So every spline-beside edge whose stations agree is unjudged, as it was
under the by-kind exemption. That covers the loft and sweep wall
junctions, which carry their builders' conventional descriptions, and
a spline face's own wrap edge or a joint between two faces of one
spline record: the identity seam (`one_surface_seam`,
`crates/topo/src/edge_wedge.rs`) answers for an analytic record only,
since a closed spline chart is smooth across its closure only where it
closes G1, and the fold reads those edges' two sides on the chart.

It covers the shared rim too. With the by-kind routing gone (closed
`work/splice/the-shared-rim-routing-exempts-a-spline-face-by-kind.md`),
every agreeing spline rim reaches `Span`, so the routing still refuses
it as `TangencyUnsupported` through `RimRouting::ChartUnread`; only
`Mixed` and `Lamina` route otherwise. The bound below is what lets a
spline rim route.

## Owed

A bound over each span of a spline face's image, of the chart's normal
(so the class and sign carry from station to station) and of its
normal curvature (so the bend does), as `NurbsLane::chart_arm` already
bounds the chart's length scale over the pcurve's box. With it,
`WedgeWalk::spanned` lets the stations' reading stand where the bound
covers the span, and the walk covers a spline face as it covers an
analytic one.

## Built (branch `embedsmooth/drift-bound`)

- **The bound.** Each spline face's chart is bounded over each span of
  the walk (an edge's run from its start through its stations to its
  end; a rim's from phase to phase all the way round) on the image's
  box of the span (`Pcurve::chart_box`): its cells' principal
  curvatures there (`NurbsLane::window_curvatures`, the quotient
  statement's cells on each span cell the box meets, memoized per span
  cell), as the sum `κ₁ + κ₂` and half the spread `|κ₁ − κ₂|/2`. Each
  span climbs a ladder of resolutions (`CellResolution::LADDER`: one,
  four, then eight pieces per span direction), finer only where the
  coarser cells do not carry it. The ladder stops short of the sixteen
  pieces `chart_arm` reads: those cost a sweep wall's validation
  seconds at opt 0 for spans the eighths do not already carry. An analytic face's are its kind's (`SpanBend::of_implicit`;
  a cone, spindle or face with no implicit form has none). A window
  past the chart's domain beyond its rounding, across a crease value, or
  on a cell the bound refuses has none.
- **The class and sign.** Along a curve on both faces the dihedral turns
  at the difference of the faces' geodesic torsions, each at most half
  its principal spread, so over a span of length at most `L` it turns
  at most `L·(τ₊ + τ₋)`. A crease carries its sine `|(n̂₊ × n̂₋)·τ̂|`, a
  tangency its cosine `|n̂₊·n̂₋|`, from the span's station (or the
  better of `(|a| + |b| − L·τ)/2` and `max(|a|, |b|) − L·τ` between two),
  decided positive at the stations' least arm under `wedge_chart_span`
  (`WedgeWalk::covers`). The stations' reading stands only where every
  span is carried; otherwise the fold escalates at `WedgeRung::Span`
  with the first uncarried span's margin (unread where a face has no
  bound), and check 4 leaves the edge `Unmarked` with no class, as
  before. The walk takes the scalar's lane (`WedgeWalk::bounded_by`,
  `T::nurbs_lane()` in check 4 and the rim routing); a walk with none,
  a dual's, carries nothing.
- **The bend.** Along a tangency the faces' normal curvatures along the
  edge agree, so `κ_rel` is the difference of their principal sums,
  turned into the plus face's normal sense; over each span it lies in
  the difference of their ranges (`WalkSpan::enclosed`), and the least
  distance from zero is decided as the tube is (`tube_separation`).
- **Witness re-pinned.** The tilted D's flip is on the quarter of its
  base arc leaving the D's corner at `(0, −1)` (the edge the old pin
  did not read: it filtered the straight base edge, whose dihedral is
  one value all along it). That quarter escalates at the span of its
  first station, `Unmarked`; the straight base edge earns its convex
  crease.

