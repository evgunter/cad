---
id: a-fillet-band-rim-phase-outruns-the-touch-concession-at-interval
kind: issue
title: A fillet band's rim phase at Interval is wider than the touch concession, so the filleted drum's injectivity check refuses Budget at Interval and holds at f64
<<<<<<< HEAD
status: dispatched
=======
status: review
>>>>>>> origin/main
opened: 2026-10-30
priority: P2
cost: M
branch: embedsmooth/rim-phase
<<<<<<< HEAD
=======
pr: 8902
>>>>>>> origin/main
---


## Finding

Found by RIMSCALAR, which runs every row of
`crates/sweep/tests/self_intersection_proves_injectivity.rs` at
`Body<Interval>` beside `Body<f64>`. The row
`a_filleted_drum_certifies_across_its_fillet` (the extruded unit disc,
its top rim filleted at `0.3`, built at each scalar by `extrude` and
`sweep::blend::fillet_edges`) reads:

| body | verdict |
|---|---|
| `Body<f64>` | Holds: 11 candidates, 581 discharged, 150 certified, 36 outside |
| `Body<Interval>` | `Refused(Budget(Depth { max_cell_depth: 40 }))`: 1161 discharged, 202 certified, 240 outside, 36 refused |

The row pins the Interval verdict as this known divergence.

**Where it departs.** The torus band's chart image of each half-rim it
shares with the wall (`v` an angle channel of winding 0) carries its
phase at Interval as `[−1.7e-14, 1.7e-14]`; at `f64` it is a point at 0.
A band cell abutting the rim from outside the band, `v ∈ [2π − δ, 2π]`,
is read outside by `injective::present_chart`'s touch concession only
where `line.lo() >= hi − few_ulps(hi)`. `few_ulps(2π)` is about
`1.1e-14`, narrower than the phase's enclosure, so at Interval the cell
is read as holding the face. The (wall, band) touching pairs there
split instead of certifying (depth 14: 8 splits at Interval to 2 at
`f64`). Their children pair wall cells just under the rim, clear of it,
with band cells outside the band but within reach of the wall, which
the distance test never separates: each split leaves one half abutting
the rim. The walk reaches depth 40 on (wall, band) pairs, which no
cross-face pair at `f64` reaches past depth 15.

**Not RIMSCALAR's cause.** RIMSCALAR's divergence was an exact
comparison on an ulp-wide enclosure: a winding's rate, `w·τ/τ`, read
by `injective::Trig::of`'s `exactly(pl, ±1)`, which the `f64` reading
holds as the point `w`. This one is a few-ulps concession calibrated
on `f64` rounding, which a derived enclosure (the fillet's torus phase)
outruns. Widening the touch to the line's enclosure would loosen a
concession. Whether to do that, to tighten the fillet's phase
enclosure at its derivation, or to read the band's rim structurally
(the band meets the wall tangentially along a rim of the band's own
chart), is the question.

Evidence: the row's `[rimscalar] the filleted drum` print, and
`injective.rs` `present_chart` (the "A cell past the line on its face
side by no more than `few_ulps` lies outside it" clause) and `vacuous`.

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

- 2026-11-14 — **Measured closed at its derivation** (BOXFINISH `boxfinish/sweep-frames`): the extrude's cylinder and rim circles now take `u_ref` from the sketch frame (here exact `(1, 0, 0)`) rather than `rim.normalize()` over rounding-width coordinates, and `self_intersection_proves_injectivity::a_filleted_drum_certifies_across_its_fillet` reads `Holds` at `Interval` as at `f64`; that row now asserts it. The touch concession's calibration is unchanged, so a band whose phase is wide for another reason would meet the same mechanism.

## 2026-12-10: re-measured, censused and a widened touch tried (EMBEDSMOOTH lane rim-phase)

Measured on hosted CI (`probe.yml`, default ε) from the scratch branch
`embedsmooth/rim-phase-probe` (main `7d86e58731` plus probes only; not
for merge).

**The finding stays closed at its derivation.** The filleted drum
holds at both scalars as built, and in six more configurations that
make its frame or its band's phase inexact: the drum moved by the
three generic poses (`generic_poses`: a turn of one radian about a
generic axis, a hundred units out, a mirror across a generic plane)
and the drum extruded from a sketch frame turned `0.1`, `1` and `π/3`
about `z`, so its `u_ref` is `(cos θ, sin θ, 0)` at rounding width.

| body | `f64` | `Interval` |
|---|---|---|
| as built | Holds, 164 discharged | Holds, 326 discharged |
| a hundred units out | Holds, 164 | Holds, 326 |
| turned about a generic axis | Holds, 718 | Holds, 718 |
| mirrored across a generic plane | Holds, 698 | Holds, 698 |
| sketch frame turned 0.1 | Holds, 173 | Holds, 335 |
| sketch frame turned 1 | Holds, 267 | Holds, 481 |
| sketch frame turned π/3 | Holds, 271 | Holds, 453 |

A print at `present_chart_in`'s touch, firing wherever the line's
enclosure fails the concession and its midpoint would pass, fires in
none of these fourteen runs (`22ad5713cc`): the doubled `Interval`
cost as built is not this mechanism.

**The mechanism is live elsewhere, and costs splits, not verdicts.**
With that print a panic (`ea11af0dc6`), the slow and fast sets of
`sweep` and `topo` were run until the probe's 180-minute limit
(about half the packages' tests reached; each test stops at its first
miss). Fourteen tests miss the touch by an enclosure wider than
`few_ulps` that its midpoint would pass: lines on tori (at `0`,
`π/2`, `5π/2`, `3π`; widths `5.9e-15` to `2.6e-13`), cylinders (at
`−0.3`, `π`, `5.02`; `2.8e-15` to `2.5e-14`) and a cone (at `2π`,
`2.4e-14`), one at `f64` (the notched half donut: the line is an
enclosure at either scalar). All fourteen are green on main, so every
one of these misses is paid for in splits below it, or sits in a row
already pinned at a refusal another row owns
(`the_bar_on_the_meridian_plane_at_interval`,
`the_vertex_on_the_box_face_at_interval`,
`the_pierced_ring_waits_on_its_caps_plane`). The rows:
`a_reflex_corner_on_a_cells_side` (`the_bar_on_the_meridian_plane_at_interval`,
`the_notched_half_donut_is_embedded_at_f64`,
`the_vertex_on_the_box_face_at_interval`),
`a_torus_wall_corner_against_its_cutting_plane` (`the_fat_rings_narrow_bar_notch_is_embedded_in_every_pose`,
`the_fat_rings_wide_bar_differences_are_pinned_in_every_pose`,
`the_pierced_ring_waits_on_its_caps_plane`),
`band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`,
`revolved_notch_bodies::at_interval::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`,
and in `self_intersection_proves_injectivity`
`a_cone_cut_through_its_axis_holds_at_its_apex_in_every_pose`,
`a_nodes_corners_hold`, `a_nodes_lens_is_parted_by_its_pencil`,
`a_notched_rod_holds_across_its_reflex_corners_in_every_pose`,
`a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose`,
`the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`.

**Widening the touch to the line's enclosure is measured worse, not
only looser.** The trial (`c2ef6d2835`) reads a cell outside where
the line lies within `few_ulps(far)` plus the line's own width of its
far side, which drops face points up to that width past the line
rather than a few ulps. Over the five test files holding the
fourteen rows (183 tests, slow set included) it turns no pinned
refusal into a hold, and seven rows that hold on main refuse
`Uncertified`, arm `Departure`, across a shared edge, six of them in
the mirrored pose at `Interval`:
`the_tie_bar_turned_is_embedded` (turned),
`a_cone_cut_through_its_axis_holds_at_its_apex_in_every_pose`,
`a_nodes_corners_hold`, `a_nodes_lens_is_parted_by_its_pencil`,
`a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`,
`the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`
(three ops) and
`the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`.
Why the departure arm then fails was not traced (inferred, not
measured: a cell read outside early leaves the pair to be decided on
a coarser cell than the arm reads on main). So the
concession's calibration is not this row's lever: it buys no verdict
and loses seven.

**What is left, and where.** Nothing refuses on this mechanism that
the census reached. The row's own witness is closed by the derivation
(2026-11-14) and pinned by
`a_filleted_drum_certifies_across_its_fillet`'s `Interval` half; the
touch is unchanged. Closing recommended. The fourteen misses are cost
only; a narrower enclosure at each family's derivation (a torus's
phase, a cylinder's cut line, a cone's seam) would take them, one
derivation at a time, if a budget row ever names one.

