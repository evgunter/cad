---
id: a-coarse-spline-round-a-chart-axis-has-no-speed-bound
kind: issue
title: a spline carrier with a span as wide as its turn round a chart's axis has no projected speed bound, where halving the span would give one
status: closed
closed: 2026-12-04
opened: 2026-12-02
priority: P3
cost: M
---


Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(branch `tesslane/projected-spline-trims`).

## What

A projected net's speed bound reads, on each knot span the edge overlaps,
the lever of that span's own `p + 1` controls' box
(`geom_brep`'s `speed::net_stretches`). A span whose box reaches the
chart's singular set (the axis; a torus's core circle) reads no lever, and
the bound refuses `NoSpeedBound::ThroughSingularSet`, though the curve on
that span may stand clear of it. The mesh then refuses the face:
`SphereTrimShape { ThroughPole }` on a chart with singular rows,
`UnsupportedCurve` on a torus.

Restricting such a span to halves (and again, while a half's box still
reaches the set) would give each half a lever wherever the curve is clear.

## Witnesses

- `pcurve_cache::speed_net_rows::a_span_as_wide_as_its_turn_round_the_axis_refuses`:
  a flat ring of 6 controls 0.29 from the axis, on a cylinder, cone, sphere
  and torus chart.
- A one-span rational quarter of a unit sphere's equator
  (`mesh::chords`' `a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses`
  builds it): its three controls box the axis.

No body the kernel builds today carries one: a fitted section has 160 to
2937 controls on the bodies measured, and the nearest a boolean builds to
a pole (a rod's wall 1e-6 m from it; 1e-7 refuses in the section) still
reads a lever on every span. An adopted or authored coarse spline edge on
a sphere, cone or torus face would.

Measured for what it buys on fitted sections: cutting each span 8 ways
brings the bound from within 5% of the sampled speed to within 0.1%.

## Closed (2026-12-04, the fix pass of PR 8033)

The stage-1 ruling that left this filed is superseded: a coarse net on a sphere face is one a user can have (the textbook one-span rational quarter of a parallel, which `step-import` mints as a `Curve3::Nurbs` edge), and its refusal read `SphereTrimShape { ThroughPole }` for a circle on the equator.

**The cure built**: `speed::net_stretches` reads the lever off the net RESTRICTED to each part of the asked span, the parts cut at the net's knots and at the image's own piece breaks (`projected::piece_controls` at `Interval`), in place of a knot span's control window. The image's pieces are the cuts this row asked for: the mint already halves a carrier until each piece's radial hull stands in an open half-plane.

**Measured**: the quarter parallel at latitude 0°, 45° and 80°, at ε 1e-9, 1e-6 and 1e-12, answers where the window refused: azimuth 2.343 over the quarter where the image moves at 1.657 (√2), 1.810 over its middle fifth. On a search of 24,480 asks over drawn nets the restricted reading answers 22,725 where the window answered 20,614, with no ask under the image's true speed. On the corpus of fitted sections it is never above the window's bound (0.991 to 1.000 of it) and every triangle count is the same.

**What is left**: a part that no piece break and no knot cuts, whose restricted box still reaches the axis, refuses `ThroughSingularSet` as before (`speed_net_rows::a_net_through_the_axis_refuses` holds the true case). On a minted image each piece stands off the axis, so that should be a curve through or within rounding of the axis only; that the restricted box of a part inherits the mint's sector condition at every scalar is not proved, and the refusal stands for where it does not. No halving of a part was built, and none is asked for here unless such an image is found.

Of the two witnesses this row named, the ring on 6 controls is no longer a row (it was not re-measured under the restriction), and the quarter of the equator is `speed_net_rows::a_rational_quarter_of_a_parallel_is_bounded_at_every_turn`.

## The quarter turned about the axis (2026-12-05, the delta review of PR 8033)

The restriction answered tightly at one pose only. The same one-span rational quarter started at azimuth τ in place of 0 has controls whose box starts `sin τ` from the axis with no piece break to cut it, so the box's lever read `sin τ` where the curve stands its whole radius off. `speed_bound(0, 1)` over the image's sampled azimuth speed (1.657), on a unit sphere's equator, its parallel at 45° and a unit cylinder's rim alike, at ε 1e-9:

| turn τ | box lever on the restriction | halved, on the hull lever |
|---|---|---|
| 0 (the mint cuts it in two) | 1.414 | 1.082 |
| 0.3 | 3.384 | 1.082 |
| 0.1 | 10.02 | 1.082 |
| 1e-2 | 100.0 | 1.082 |
| 1e-3, −1e-3 | 1000 | 1.082 |
| 1e-4 | 1.0e4 | 1.082 |
| 1e-6 | 1.0e6 | 1.082 |
| 1e-9, 1e-12 (the mint cuts it) | 1.414 | 1.082 |
| π/4 | 1.414 | 1.082 |
| 1.2 | 2.760 | 1.082 |

At ε 1e-12 the mint does not cut at τ 1e-9 and the box read 1.0e9. On the mesh, read from `mesh::chords` and not run on a body (no body with a face bounded by a one-span rational conic edge was built; it needs a STEP fixture): a sphere edge's count past `MAX_SPHERE_EDGE_CHORDS` refuses `SphereTrimShape { ChordBudget }`, so at τ 1e-6 an arc of the equator read "passes so near a chart pole" again, under another cause; a cylinder, cone or torus arm has no per-edge budget and would have chorded a rim a thousand times too fine at τ 1e-3.

**The cure built** (`speed::part_stretches`, `speed::hull_levers`): a part is halved while its upper bound on `ρ` exceeds twice its lever, to a depth of 20, and its lever is the hull lever (the least `d·p` over the part's restricted controls, along the controls' mean and along the midpoint of its two end controls), the box's where the hull gives none. Neither alone does it: halving alone reads 1.27 to 1.56 on the quarter, the hull lever alone 1.41 and up to 151 times apart between two turns of one arc. On a torus a part is halved on the same terms against the core circle too: the same quarter taken round the tube and started at tube angle `s` read `1/s` times its speed on the meridian box alone (8,177 at most over 600 drawn meridian arcs) and reads 1.27 to 1.56 halved (1.58 at most); no hull lever stands in the meridian half-plane, so there it is halving alone.

**Measured, and not proved**: how loose a part's lever reads no longer follows the frame's turn. Conic arcs minted through `chart_pcurve`, each at 24 turns about the axis (or 24 places round the tube), 300 seeds, the largest bound of an arc over its least: 1.381 at most on a unit sphere's small circles (60,000 arcs, down to `1e-5` from the pole axis), 1.306 on a cylinder's plane sections (60,000), 1.497 on a torus's meridian arcs (180,000), 1.335 on a cone's tilted sections down to `1e-4` above its apex (60,000). On the box alone with no halving the sphere's and cylinder's read 808 and the torus's 3,716. None refuses and none is under the image's sampled speed. The depth is what the neighbourhood of a pole needs: at 6 an arc 0.0018 from a pole read 1.718 apart between two turns, and arcs `1e-3` to `1e-2` from one up to 182.8. The residue is `the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved`. The search over drawn nets answers 99 in 100 asks where it answered 92. On the corpus of fitted sections (58 section half-edges, 72 triangle cells) no part halves at either depth, the bound is 0.995 to 1.000 of the box's, and 68 of the 72 cells are the same; the four that move are the turned ball at δ 1e-3, fewer by 2 to 4 triangles of about 2,800.

A part that truly reaches the axis halves to the depth and refuses as before; only the halves that reach or touch the axis halve again, so that costs a few restrictions a level (79 for a segment through the axis asked whole, half a millisecond). A part that stays wide however it is halved (a stretch along a torus's core circle) would double its count a level; a budget of 512 restrictions a part ends that, and the rest of the part is read as it stands. Rows: `speed_net_rows::a_rational_quarter_of_a_parallel_is_bounded_at_every_turn` (a stated 1.2 on 1.082), `a_quarter_round_a_torus_tube_is_bounded_at_every_phase` (1.7 on 1.56), `an_arc_by_a_pole_is_halved_until_each_parts_lever_is_its_own`, `an_arc_two_thousandths_from_a_pole_reads_alike_at_every_turn` (1.2 on 1.086), `a_net_along_a_torus_core_circle_refuses_within_its_budget`, `a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded`, and in the slow set `speed_net_search::a_drawn_arcs_bound_holds_at_every_turn_of_the_chart_frame` and `a_drawn_meridian_arcs_bound_holds_wherever_it_sits_round_the_tube` (the halving factor, 2).
