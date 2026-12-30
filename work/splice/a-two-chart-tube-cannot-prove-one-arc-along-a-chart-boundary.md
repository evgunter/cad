---
id: a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary
kind: issue
title: "The two-chart tube's one-arc walk is undecided where a cut box holds a solution that is no isolated root of one face: a rim along a chart's boundary row, or a carrier ending on the domain sides of both charts (the sheath grafted on its blade hits both)"
status: open
opened: 2026-10-28
priority: P3
cost: H
refs: [plane-nurbs-certificate-refuses-at-rest-rows-of-lofts-and-sweeps, a-rim-between-two-spline-walls-is-certified-against-a-fitted-image-not-its-exact-one]
---

Lily wall 8's next stop, found by SPLICE's rim-exact-image lane once
`edge_nurbs::nurbs_pair_limbs` read the rim's limbs 1 and 2 through
each wall's exact `IsoArc` image. Re-derived 2026-10-28 from the
measurements below, after PR 5907's two reviews disagreed on whether
a rim inside both charts certifies. It is filed here because the
ground is the SSI tube's (`ssi/four.rs`, `ssi/certify.rs`); SPLICE's
lily witness waits on it.

## What

`nurbs_pair_limbs` certifies limb 3 through `ssi::certify::certify_branch`
with the two-chart tube (`probe_tube_pair`). `ssi::four::one_arc_pair`
cuts every chain box to the product of the two charts' knot rectangles
(`Box4::of_charts`). It then asks each cut box for exactly two boundary
roots, each isolated on one face by a Krawczyk test (`face_roots` over
`face_walk`). A solution of the pair that is not an isolated root of a
single face makes `face_walk` run to `EXIT_DEPTH` and return `None`,
which `limb_three` reads as `OneArcRefusal::Undecided`. Two shapes
reach it:

1. **The carrier runs along a chart's boundary row.** The whole arc
   lies on that face of every cut box (`v_a = 0`, axis 1), a curve of
   solutions rather than isolated ones. One chart's boundary is
   enough. Every exact arc-rim image is a boundary row
   (`arc_rim_images` reads boundary rows only), so every rim that
   reads an exact image reaches this.
2. **The carrier ends on the domain sides of both charts.** The end
   state lies on two or more faces of the first or last box at once,
   on their shared edge (`u_a = 0` with `u_b = 0`, or a corner). This is
   `a-pair-walk-end-at-a-domain-corner-refuses-undecided`'s shape (merged
   below), which it recorded as having no consumer; lily is one.

It is conservative, not unsound. Its siblings are
`plane-nurbs-certificate-refuses-at-rest-rows-of-lofts-and-sweeps` (the chart
tube along a fit's window edge) and the corner case above.

## Measured (2026-10-28)

Rings of revolution about `z`, `turn = 1.2` rad, `m` rational sub-arcs:

- the cylinder `z ∈ [0, 1]` and the annulus `r ∈ [1, 2]` meet along
  their shared `v = 0` row ("boundary");
- the cylinder `z ∈ [−1, 1]` and the annulus `r ∈ [0.5, 2]` meet along
  their interior unit circle ("interior").

The rim is the unit circle over a span centred in the turn.
`face_walk` instrumented with a temporary print, not committed.

| placement | span | m | ε 1e-9 | ε 1e-6 | the walk's failing face |
|---|---|---|---|---|---|
| interior both | 0.03 | 1, 64, 512 | `Ok` (hull 8.9e-10 at m = 1) | `Ok` (m = 512) | — |
| interior both | 0.1, 0.3, 0.6 | 512 | `Ok` | `Ok` | — |
| interior both | 0.9, 1.1, 1.19 | 512 | `Ok` | not run | — |
| interior both | 1.2, the whole turn | 512 | `Undecided` | `Undecided` | box 0, `u_a = 0` with `u_b ≈ 0`: an end on both charts' sides |
| boundary both | 0.03, 0.1, 0.3, 1.2 | 1, 64, 512 | `Undecided` | `Undecided` (m = 512, and 0.6) | box 0, `v_a = 0`: the arc on the face |
| boundary one chart | 0.03 | 1, 64 | `Undecided` | not run | box 0, `v_a = 0` (the cylinder's row) |

Interior and one-chart rows with `m ≤ 64` over spans past 0.03 stop
earlier, at limb 2's `ImageMiss` on the fitted image, and do not reach
the tube.

So the span, ε and the sub-arc count do not decide `Undecided`. They
decide only whether limb 2 lets the carrier reach the tube. What
decides it is where the carrier lies against the cut box: along a
boundary face, or ending on two charts' sides. That is the setup
difference between PR 5907's two reviews. r1's interior control used a
√ε-scaled span, which certifies. r2's interior rows used the whole
turn, so their ends sat on both charts' `u` sides.

**Lily**, the sweep row (`a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim`)
at ε 1e-9: the rim is the full `v = 0` row of both walls, so it has both
shapes. The walk fails first at shape 2, box 0's face `u_a = 1` with
`v_a ≈ u_b ≈ v_b ≈ 0`, the end at a corner of both charts. Shape 1's
face is behind it in `face_roots`' face order. Payloads:

- `PlaneNurbs(TubeNotOneArc { rungs: 16, cause: Undecided(ssi_tube_one_arc,
  MarginDiag(Invalid)) })` at ε 1e-9 and 1e-12, both orders;
- `rungs: 8` at 1e-6;
- the tour's lily wall 8 at default ε reads
  `TubeStraddles { Zero(margin 0.0), boxes: 16 }` instead. That is a
  rung that was no graph, whose zero lower bound is read as a decided
  verdict (`a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero`).

Fixing shape 1 alone does not move lily.

## Owed by whoever closes this row

`nurbs_pair_limbs`' exact arm has two readings that no row can guard
while every exact chart refuses here. Each needs a row that reaches
`Ok` through an exact chart:

- **Its limbs 1 and 2.** On an exact chart the lane reports the exact
  certificate's `max_residual` and `envelope`. Zeroing them turns no row
  red today: PR 5907 review r1's `exact_limbs_zero` mutant survives.
- **Its tube image.** On an exact chart the tube is built about a
  polyline through the exact image at the fitted image's knots, so the
  banked tube's pads sit about that polyline, not the fitted feet.
  Swapping in the fitted image turns no row red today, since the feet
  match the exact image to the foot's precision. A row that tells them
  apart needs feet off the exact image's row: a closed chart's other
  boundary row, or a foot settled off the rim.

## What is open

A one-arc proof for a carrier that runs along a boundary face of a cut
box, and for an end on two faces of one. Options:

- prove over uncut boxes against the charts' own extension;
- read a domain face that holds the carrier as a face the arc runs
  along, rather than one it crosses;
- count a root on a shared edge once, as the corner row asks.

Either way, the section's accounting has to bank the same region the
proof reads. Until then, every rim between two spline walls that is a
boundary row of either refuses at limb 3. That covers every loft or
sweep body grafted on another at a shared section.

A question, not a fix (SPLICE orchestrator): when the arc is a shared
boundary row of both charts, can limb 3's one-arc question be answered
from that structure rather than from a box search? C5's "topology
decides first" rung is the echo. Each chart's certified `IsoArc` image
already states that the carrier is that chart's boundary row over the
edge's span. Unasked: whether that, with the two charts' transversality
along it, is enough to show that no other arc of the pair's locus lies
in the tube's region.

## Named, not answered (2026-10-28)

The walk's `Undecided` for this shape now refuses by name
(`the-two-chart-tube-refuses-a-carrier-along-a-chart-side-undecided`):
`OneArcRefusal::AlongSide { chart }` for a carrier along a chart's
domain side, `EndOnSides { sides }` for an end on two or more domain
sides at once. That changes the payload, not the reach: no row the
shape refused now certifies.

## Narrowed (2026-10-28)

A rim that is a row on both walls' chart boundaries no longer reaches
this tube: the boolean recovers it as the walls' shared row, D2's
structural selector, certified per wall with no limb 3
(`the-boolean-recovers-no-structural-selector-for-a-rim-known-in-advance`,
closed). The sheath grafted on its blade (lily wall 8 until 2026-10-29, now
the sweep row `a_sheath_grafted_on_its_blade`) is past this site.

Of the two owed rows:

- **The exact limbs** are now guarded. `nurbs_pair_limbs`' exact arm and
  the shared row's certificate read an exact image's limbs through one
  accessor (`PcurveCertificate::limbs`), and zeroing it reds
  `a_rim_on_both_walls_rows_is_a_certified_shared_row`.
- **The tube's image** stays unguardable, for the reason this row gives:
  every exact chart image is a boundary row, and a witness along one
  refuses here (`AlongSide`), so no exact chart reaches `Ok` in the witness lane.

What stays open is the witness lane's: a rim that is a boundary row of
one wall only (a graft of one body's section across the other's
interior), and shape 2's end on two charts' sides. Neither has a
consumer today.

## Re-banded P0 → P3 (SPLICE, 2026-10-29)

Lily wall 8 no longer waits on this row. PR 5959 gives a rim that is a
domain-side row of two spline walls a structural selector, certified per
wall with no limb 3. Lily's own rim then refuses at a tangency (two
points), and the scene is being re-spelled as one loft. No consumer
reaches this shape today. It is still a real gap for a witness-selected
carrier, so it stays open at P3 until one does.


## A departure reading for the end-on-sides case (2026-10-31)

From `splice/rim-sector-clearance` (PR 6157), via its review's sweep. `ssi/four.rs` reads an end lying on two or more domain sides only by box walk and `end_box`, and names the failure `Shortfall::EndOnSides` (`one_arc_pair`, `sides_at`). It has no departure reading. The curve × face arm had the same gap at an end on a chart's domain edge, and now clears it with a sector (`geom_brep::curve_face::spline_face`, `Pair::sector`). The mean value theorem over a one-sided box at the end bounds every solution within the band of the end wherever the departure is certified to leave on the far side of each side. The two-chart tube's analogue would be the section's departure at the end against each side's inward direction on both charts: a box one-sided in each held coordinate, its solutions bounded by `F`'s value at the end alone. This is one candidate certificate for this row's corner case, not a ruling on it. See `an-end-on-a-rim-inside-its-carrier-reads-no-sector` for the arm's other residue.

## Merged from `a-pair-walk-end-at-a-domain-corner-refuses-undecided` (2026-12-24, tracker clean-up)

Shape 2 above, in its simplest pose. `one_arc_pair` asks each box for two boundary roots; a locus entering through a corner of a chart has its root on two faces' shared edge, which no single face's Krawczyk test isolates. It refuses typed (`OneArcRefusal::EndOnSides { sides }`) and is conservative.

- **One chart's corner.** The bilinears `(0, u, v)` and `(u − ½, 2v − ½, 2v − ½)` cross on `u₁ = v₁` from corner to corner of the first, with ends `[0, 0, ½, ¼]` and `[1, 1, ½, ¾]`.
- **A corner of both.** The sheet `z = 0.2xy` against `z = x − y/2`, `y ∈ [0, 1.5]`, sharing the corner `(0, 0)`: `section_cert_spline_pair_rows::a_shared_corner_the_section_leaves_is_a_region_and_one_it_enters_starts_a_branch`. The corner reading (`ssi/pair.rs` `PairCorner`) already holds that cell's section to one monotone arc, which may serve as the end's box.

On the shared edge two coordinates are held, which leaves three equations in two unknowns, so a root there wants a test of its own.

## 2026-12-24: two straight lofts stacked on each other stop here

An ordinary union reaches shape 1. Two lofts of square sections, one
standing on the other with the same square at the rim, refuse at the first
of the rim's straight edges, at ε 1e-6, 1e-9 and 1e-12, in either order.
That makes this row P0:

- below, squares of half-width 1, 1.3, 1 at `z = 0, 0.5, 1`; above, 1, 1.2,
  1 at `z = 1, 1.5, 2` (a crease at the rim);
- below, 0.7, 0.9, 1; above, 1, 1, 0.9, at the same heights.

`EdgeUndescribed { failure: Intersection, cause: DescriptionUncertified {
error: PlaneNurbs(TubeNotOneArc { rungs: 20, cause: AlongSide { chart: 0 }
}) }, fitted: false }`

(`rungs` is 15 at 1e-6.) The rule that a wall's row within ε of its partner
is the edge (`one_arc.rs`, `side_piece`) reads the one-chart tube, and does
not reach this one: measured on main at `b3444ddeb2`, which has it.

**Why the tube is asked at all.** The rim is a row on a domain side of both
walls, and such a rim is certified as a shared row with no tube
(`crates/topo/src/pcurves/mint.rs`, `seam_intersection`). Both images here
are read as those rows (`Pcurve::IsoLine`, `v = 1` and `v = 0`). But
`IntersectionDraft::of` (`crates/geom-brep/src/certify.rs`) keeps an edge's
own carrier only where it is curved, and draws a straight edge again as a
chord over `[0, length]`; `IntersectionDraft::shared_row` states no row over
a chord. So a straight rim goes to the tube and a round one does not. A fix
has to state the row over the interval that its two images were read on: the
low-first edge's own is `[−2, 0]`, against the chord's `[0, 2]`.

A boss whose rim lies on part of a side of the wall below, or on the end
of one, refuses the same way at 1e-9 (`rungs` 18 and 17). The same lofts with rounded
corners have no straight edge at the rim, and unite
(`crates/sweep/tests/walls_that_share_a_side.rs`,
`a_round_loft_stacked_on_another_unites`).

**They no longer stop here (2026-12-24).** The describer asks for the
shared row over the edge's own carrier and interval, whatever the
carrier's shape (`IntersectionDraft::shared_row`), so the straight rim is
certified as a row of both walls and the tube is not asked. The first pose
unites at ε 1e-6, 1e-9 and 1e-12 in both orders, and so does the second
(`crates/sweep/tests/straight_lofts_stacked_on_a_shared_rim.rs`). The
second is a shallow crease and not smooth: the walls' slopes at the rim are
0.118 and 0.093. This row is P3 again: what is left of it is the rim that is
a row of one wall only, and the end on two charts' sides, and neither has a
consumer.

A boss on part of a side is certified the same way
(`a_shared_row_is_certified_per_wall.rs`,
`a_straight_rim_on_both_walls_rows_is_a_certified_shared_row`), but its
union, past the describer now, stops at the interior-loop guard
(`CurvedPairUnsupported { site: InteriorLoopGuard }`).

## Shape 2 is answered (2026-12-30)

An end on two or more domain sides at once is read by `ssi/four.rs`,
`end_on_sides`: a cell about the end, one-sided in every held coordinate, over
which the section's direction has one sign across each of those sides, all into
the domain or all out of it. Two solutions on those sides would have to lie
farther in and less far in than each other at once, so there is one, and the
mean value places it. This is the departure reading that the 2026-10-31 note
proposes. Both merged poses are rows
(`an_end_on_several_sides_is_reached_where_the_section_crosses_them_all`, and the
corner of both). `EndOnSides` is left where the section runs along one of the
sides at its end.

Shape 1, a carrier along a boundary row of one wall alone, stays open here.
