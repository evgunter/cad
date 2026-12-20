# R1 delta, PR 9679 (graph at the join), on dd5803a5af

Received 2026-12-20T21:39:13Z from `session_018u3gVFra7PCHVv1riyJw4g`. Verbatim:

9679 DELTA CLOSED

Head checked: dd5803a5af (`git diff fed0546f94 dd5803a5af`, 3 files, read in full). No MAJOR remains. Two MINOR and four NOTE below; none blocks.
One correction to the dispatch: the frozen head I reviewed was 4de44b4752b, not fed0546f94. fed0546f94 is a merge of main on top of it with no unit change, so the delta base is right either way.
Probes: `embed/graph-at-join-review-dbb15d-delta` (b4aeceb89c): `R1_MUTANT` switches ported to the fix head, rows `injective::carrier_lap_delta_r1::d1..d3`. Line numbers are dd5803a5af's `crates/topo/src/injective.rs`.

## The adjudicated items
1. **Lap arithmetic (my M1): CLOSED, demonstrated.**
   - `parts` counts `ceil(lo((a−t1)/W)) ..= floor(hi((b−t0)/W))` over the enclosed width; I checked the inequality against the doc's statement of it and it is the right one, outward at both ends.
   - d1: 312 point readings within 6 ulps of 4 lap boundaries on 6 spans (the ring's, (0.1, 0.4), 1e6+(0.1, 0.4), (−3.3, 7700), a 1e-3-wide span, (−1/3, 2/3)), ends 1e-3 apart, each checked against exact rational arithmetic: **0 misses, 0 refusals**; at all 19 exact boundaries both ends are held. On the frozen head the same style of table had 2 misses and 41 refusals.
   - d2: pieces starting 1 to 4 ulps before a cusped join, and ending 1 to 4 ulps past it, on all 6 spans: no graph over ±y from any.
   - My p6 and p7 are now the PR's own rows (`a_cusp_…` second piece; `a_point_an_ulp_short_of_a_lap_boundary_…`). The old count restored (`floor_count`) reds 4 rows; the new count rounded inward (`count_inward`) reds 2.
2. **`graph_pieces` through `CarrierLaps`, built once: CLOSED.** `of_rim` once, `carrier_direction` for both directions of choice. `bare_direction` reds `the_graphs_direction_past_the_span_is_the_loops`.
3. **The join's gap: CLOSED, by the preferred route.** `graph_root` holds the join parameter, which `parts` reads on both laps, so the root is the hull of the two ends and `corner_value` holds the reading off either. `root_one_lap` (root read on the bare carrier) reds `a_corner_at_a_gapped_join_is_read_off_both_its_ends`. The membership side's step is stated at `graph_slope` as the vertex's residual under DESIGN. See N1.
4. **Pins: CLOSED.** `params_nolap` → `a_curve_zero_across_…`; `closed_geom` → `an_open_edge_whose_ends_coincide_…`; `no_refusal` → `a_range_over_many_laps_is_refused`; the bound has its reason at `:2152`.
5. **Refusal as a refusal: CLOSED.** `enclosure`/`deriv`/`eval`/`junction` return `Option`; `graph_pieces` propagates with `?`; `edge_piece` reads a refusal as meeting, said at the site. Nothing takes `pmid` of a refused read.
6. **Style: CLOSED** except the leftovers under N3.
7. **Filed: CLOSED.** `work/embed/a-spline-curve-zero-not-read-across-a-join-repeats-by-a-turn.md`, P2, with its probe and why no wrong verdict is reached.

## Mutants on dd5803a5af (gate env), against `injective::carrier_lap_rows` (12 rows)
- `seam_conic` → `piece_at_its_join_is_the_cyclic_run`
- `noshift` → 6 rows (`points_a_lap_on`, `corner_at_a_gapped_join`, `cusp`, `point_an_ulp_short`, `range_from_the_first_piece_a_lap_on`, `graphs_direction`)
- `one_side` → `cusp`
- `nospan` → 9 rows
- `turn` → `a_curve_zero_across_…`
- `params_nolap` → `a_curve_zero_across_…`
- `cut_inward` → 10 rows
- `no_refusal` → `a_range_over_many_laps_is_refused`
- `closed_geom` (in `of_rim`) → `an_open_edge_whose_ends_coincide_…`
- `floor_count` → `corner_at_a_gapped_join`, `cusp`, `point_an_ulp_short`, `range_from_the_first_piece_a_lap_on`
- `count_inward` → `corner_at_a_gapped_join`, `range_from_the_first_piece_a_lap_on`
- `zero_width_net` (a zero-width part read by the net doors, the first fix commit's reading) → `a_range_touching_a_lap_boundary_is_read_not_widened`
- `root_one_lap` → `corner_at_a_gapped_join`
- `bare_direction` → `graphs_direction`
- `float_width` (`lap_width` returning `at(t1 − t0)`) → none of the 12.

## Remaining findings

**m1. `float_width` surviving is a test gap, not an equivalent mutant; the lane's account of it is wrong. DEMONSTRATED. Class: test gap + claim. MINOR.**
- Under `float_width`, d1's exact check finds **7 misses in 312**: 6 at exact lap boundaries where only one end is held (e.g. the ring's span at `t0 + 2w` = 0x1.eeb76bb8691e4p-2: start held, end not), and 1 true miss, span (0.1, 0.4) at x = 0x1.6666666666667p-1, which is 2.8e-17 into its lap and reads the far end only. So `parts` does not "read both laps within rounding" with a float width; the enclosed width is what makes the boundary count outward.
- The code is right (0 misses as written), so this leaves no hole in the tree. It leaves a regression unguarded on the carrier side: a float width used in `parts` alone would turn no carrier row red.
- At the shared home it is caught, but by the chart's row: `float_width` in `lap_width` reds `injective::lap_review_rows::a_members_parameters_enclose_its_place_outward` (739 of 740 `injective::` pass). One carrier row would close it: a point exactly at `t0 + 2w` on the gapped loop holding both ends.
- Acceptable to merge with; I would add the row.

**m2. An in-span range that touches the span's start or end now reads the far end too. DEMONSTRATED (d3). Class: code (completeness), NOTE-to-MINOR.** The in-span fast path is gone. On the cusped loop, `(t0, t0 + 0.02w)` has parts `[(t1−2ulp, t1), (t0, t0+0.02w)]` and deriv.y ∈ [−4, 8]; `(t1 − 0.02w, t1)` likewise; before, each read its own side. It is the stated rule ("never neither") and conservative: a piece ending exactly at a kinked join refuses where it used to read one side. On a G1 join it costs nothing. The whole span now meets 3 laps. It is also a plausible part of the ring's 540 s → 609 s; I did not measure that.

**N1.** The module's "ε concessions" list still does not name the closed spline's join; the concession is stated only at `graph_slope` and `graph_root`. Doc only.
**N2.** `Along::over`'s `periodic` moved from "is a circle" to `is_conic` (circle or ellipse), `:3655`, under the "one conic test" item. Its own doc says a chart line's carrier is a line or a circle, so I expect no body reaches the difference; it is a behaviour change the lane did not list. unsure.
**N3.** Style leftovers: `edge_piece` still binds the width as `let lap = lap_width(…)` (`:23279`), so "lap" is still a width in one place (sure); `ChartCurve::reduced` keeps its own float `lap_of` floor with a ±1 margin (`:11525`), a second lap count beside `parts`' (pre-existing, likely); the rows' `holds` is an overlap test under a containment name, now with widths bounded beside it (likely).
**N4.** Zero-width parts are read by the closed form for every carrier, lapped or not, so an open edge's degenerate range now reads a point where it read the whole line. Tighter and sound; a change outside "closed splines only".

## The kernel reds at d3bea428f6
- At dd5803a5af, gate env, both rows **pass**: `self_intersection_proves_injectivity::an_embedded_triangle_loft_holds` 0.145 s, `a_wall_against_itself_at_its_collapsed_side::a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out` 0.154 s.
- Hosted: CI run 50678592164 on dd5803a5af is `completed/success`, `test (kernel)` and the slow-set job included; neither row is in the slow filter, so both ran there. CI run 50670379930 on d3bea428f6 is `cancelled`.
- I did not build d3bea428f6, so the reds themselves and the lane's cause (zero-width parts read as the whole line) are not verified by me. What I can say: with that reading restored (`zero_width_net`) the unit row `a_range_touching_a_lap_boundary_is_read_not_widened` goes red, and the switch is test-only so it could not be applied to the sweep rows.

## Not re-checked
- The ring row (609 s by the lane's report): not re-run. My independent sampling of the section from the first review stands (the body is unchanged by this fix).
- rustdoc, clippy, gates, the fast sets: hosted CI's `lint` and `test (kernel)` on dd5803a5af are green; not re-run here.
- The pending main merge: ignored as asked.

## Executed
- Gate-env builds of topo's lib tests and `sweep::all` at dd5803a5af plus inert switches.
- The 12 PR rows; d1–d3; 15 mutants × the 12 rows; `float_width` × d1 (exact check in Python fractions) and × all 740 `injective::` rows; the two sweep rows.
- Wall clock: about 70 minutes, most of it two builds.
