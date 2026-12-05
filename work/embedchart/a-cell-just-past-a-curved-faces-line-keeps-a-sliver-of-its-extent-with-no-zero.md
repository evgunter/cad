---
id: a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero
kind: issue
title: A curved face's cell that lies just past one of its lines, by the touch, keeps a sliver of the face's extent (the extent read off its rows' looser end enclosures at Interval) presented with no zero, which no separator parts at any depth
status: closed
closed: 2026-12-05
pr: 8266
opened: 2026-12-02
priority: P0
cost: M
---


**Ground.** It depends on the reading chosen: reading (1) below is
in `clearance::extent_of` (`crates/topo/src/clearance.rs`, EMBEDWALK's),
reading (2) in `present_chart_in` (`injective.rs`, EMBEDCHART's, a
curved face on its chart). Filed on `work/embed/`
because the branch that found it (`embedcorner/tangent-pair`) is based
on `embed/stuck-typing`, which predates the split into `work/embedchart/`;
move it there when this lands.

## Finding

Found by EMBEDCORNER's lane `embedcorner/tangent-pair` (2026-12-02),
tracing the three `Interval` witnesses of
`a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving`
that its fix does not move. In each, a cylinder face (a fillet's or a
chamfer's, or a rounded outline's wall) is presented in a depth-40 cell
as a rectangle `1.5e-14` to `1.3e-13` of a turn wide with `Zero::None`,
against a partner presented on the shared edge or vertex; no separator
signs a sliver that lies on the shared cell to rounding, by value, and
the pair splits to the floor.

The sliver is the face's extent, not the face. In `present_chart_in`
(`crates/topo/src/injective.rs`), the cell is first clipped to the
sheet's copy of `Boundary::extent`; then the face's line at that end
(`u = 2π` on the copy, the shared edge or the face's own edge) has the
cell on its non-face side by the touch (`line.lo() >= hi - few_ulps(hi)`)
and is pushed to `outside`. Another line crosses the cell (the corner's
other edge, at `v = 0.1` or `v = -0.025`), so `inside` is set, the
`outside` line is dropped (no `vacuous` read), and no clip names the
shared edge. The extent's copy reaches into the cell past the line by
more than `chart_slack` (`sheets`), so the cell is not missed either.

Why the extent overhangs its own line: `clearance::extent_of` takes the
hull of the outer loop's rows' end enclosures, and a row moving along
`u` (the arc at `v = -0.025` from `u = 0` to `π/2`) has its ends read
through its lifted parameters, `u ∈ [−4.3e-14, 4.3e-14]` and
`[π/2 − 1.3e-13, π/2 + 1.3e-13]`, where the held lines at those ends
are `u = 0 ± 1e-323` and `π/2 ± 1.8e-15`.

## Evidence (measured on `embedcorner/tangent-pair-measure`)

`TMP_CHART=1`, `[S]`/`[C]`/`[X]` rows:

| witness (sweep, `Interval`) | face | cell `u` hi | line (`outside`) | sheet copy lo | sliver |
|---|---|---|---|---|---|
| `band_closed_mixed_chain_shapes::turned_and_moved_rounded_rectangles_chamfer_whole` | cylinder `3v1` vs plane `10v1` across `25v1` | `6.28318530717958712` | `[…58179, …59156]` | `6.283185307179572` | `1.5e-14`, `Zero::None` |
| `band_mixed_corner_reach::the_short_and_close_witnesses_build_at_their_closed_forms_at_interval` | cylinder `18v1` vs cylinder `19v1` at `24v1` (`Budget(Depth)`) | `2π` | `[…58534, …58801]` | `6.283185307179544` | `4.3e-14` |
| `band_open_mixed_chain_shapes::a_turned_l_plates_run_builds_at_interval` | cylinder `4v1` vs plane `3v1` across `9v1`; cylinder `4v1` vs `15v1` | `2π` | — | `6.283185307179573`, `…509` | `1.4e-14`, `7.8e-14` |

At `f64` the same cells read the line as touching and the extent's end
as the line's, and every one of these bodies embeds.

## Evidence (EMBEDCORNER's `embedcorner/coordinate-line-corner`, PR 8159)

The body row
`self_intersection_proves_injectivity::a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose`
pins two of its legs refusing here: at `Interval`, turned about the
generic axis and a hundred units off, torus `4v1` against the cylinder
`8v3` across the parallel `7v1` refuse `Uncertified` at depth 40. The
cylinder's cell is `u ∈ (6.282418316785645, 6.283185307179587)`,
`v ∈ (−1.32e-3, 3.2e-15)`, its local edges the ruling at the chart's
seam and the parallel, its one vertex `4v1`; `sheets` reads the copy
`Copy(6.283185307179533, 8.283185307179613)`, so the cell keeps a
sliver `5.4e-14` wide of the extent past the ruling, and the clips
return `Local`. Measured with prints at `sheets` and `curved_walls`
(`embedcorner/coordinate-line-corner-measure`). The same legs at `f64`,
and the pose as built at `Interval`, are `Embedded`.

## What a fix needs

Either reading closes it; they differ in where the concession is
stated, so it is a choice, not taken here:

1. **The extent off its lines**: on an axis where a held line bounds
   the face at the extent's end, the end is that line's enclosure, not
   a moving row's end enclosure (the two rows' readings of one corner
   vertex, which the joint already bridges); or
2. **The touch at a convex corner**: a line that has the cell outside
   it by the touch says the cell holds none of the face where every
   line the cell is inside meets it at a convex corner (`convex`), with
   the cover (`sides_are_the_faces`) holding.

## 2026-12-05: the fix (`embedchart/extent-sliver`)

Reading (1), in `clearance::extent_of`: a face's extent is read at its
corners. Where the chain passes from a row holding an axis to one
moving monotonically on it, the moving row's end there is the overlap
of the two rows' end enclosures; an axis a row is monotone on is read at
its ends, any other by the row's chart box.

Before (main) → after, at `Interval` (sweep `all`, dev profile,
opt-level 1):

| witness | main | branch |
|---|---|---|
| torus/cylinder cut, turned and a hundred units off | pinned `Uncertified` across `7v1` | `Embedded` |
| rounded pocket on the grid, as built / turned / a hundred units off | pinned at an edge; main `139954ba57` refuses `Budget { Depth 40 }` `3v1 × 39v3` (red on main) | `Embedded` |
| `a_nodes_corners_hold` `∪`, six legs | pinned refusing | `Holds` (off the grid mirrored still refuses) |
| crossing rods off the grid, `B ∖ A` | pinned across the mitre's ellipse | `Embedded` (`A ∪ B`, `A ∖ B` off the grid were already `Embedded` on main `139954ba57`, GREEN's row on PR 8236) |

The three sweep witnesses this row names
(`turned_and_moved_rounded_rectangles_chamfer_whole`,
`the_short_and_close_witnesses_build_at_their_closed_forms_at_interval`,
`a_turned_l_plates_run_builds_at_interval`) already build on main and
still do.

## 2026-12-05: review fix pass

How a corner is met now depends on what the joint's two ends are
(`clearance::Meet`). At `Interval` on a chart with no singular set they
are met by `Real::meet_readings`, and a disjoint pair is loud. At `f64`
(rounded values, not enclosures) or on a chart with a singular set they
are met where they overlap, and each corner that narrows is recorded by
its vertex. On a spline net (whose joints state a gap) no corner is
met. `face_extent` keeps the met hull only where every recorded vertex
is decided off every singular point by `vertex_at_singular_point` at
the question's band (`Boundary::chart_extent`); otherwise it keeps the
unmet hull. The band-free distance test (`off_every`) is gone.

## Landed; closed (EMBEDCHART, 2026-12-05)

PR 8266 (`embedchart/extent-sliver`) merged at head `86ffe8fa9f`, after
a dual review (both APPROVE-WITH-FIXES) and a fix pass:
- the singular guard is now the lift's own `vertex_at_singular_point`
  at the question's band (`Boundary::chart_extent`);
- the meet is loud at `Interval` off any singular set, recorded at
  `f64` and on singular charts, and absent on spline nets;
- `meets` has rows through `lifted_rows`.

The torus cut, the pocket, the node union and the crossing rods'
`B ∖ A` at `Interval` now read `Embedded`. Follow-ups are filed in the
PR body, among them the touch's own rounding
(`the-touch-rounds-its-own-slack-and-admits-a-cell-past-chart-slack`).

## 2026-12-05: the loud meet was wrong (`embedchart/extent-meet-disjoint`)

The review pass's loud meet (`Meet::Loud`, `Real::meet_readings`)
panicked on main under debug assertions on the coaxial seam's `B − A`
at `Interval` (`sweep::all a_reflex_corner_on_a_cells_side`, two
rows). On its torus the row holding `v` at the vertex
`(1 + √3/10, 0.1, 0)` encloses `v = −π/6`
(`[−0.5235987755983028, −0.523598775598293]`); the column `u = 0`
leaving it is a harmonic read at its edge's stored parameter
`0.5235987755983166` (a point interval, `1.8e-14` past `π/6`), so its
entry is `[−0.5235987755983187, −0.5235987755983146]`, `1.5e-14` short
of the row's. Neither is unsound: the lift's corner of a row and a
column is the meet of their held values and reads neither end
(`Lift::joint_point`), and an image at its edge's stored parameter lies
within the body's tolerance of the vertex, not on it. So two ends at
such a joint need not overlap.

Now (`Meet::Enclosed`) a pair that overlaps is met as before, nothing
recorded; a disjoint pair is not met, the moving row keeping its own
end, so the extent is the unmet hull at that joint. Release had read
the pair as poison and given no extent; a disjoint pair now costs only
that joint's narrowing. Pinned by
`clearance::extent_rows::the_coaxial_seams_disjoint_joint_reads_the_unmet_ends`.
