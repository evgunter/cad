# Second fix list: a collapsed side reads its lever (PR 9698), after the delta reads

You are the implementer of PR 9698 (`boxfinish/collapsed-side-lever`). Two delta reads covered your fix pass at the frozen head `e33037882c`, and both are NOT-MERGEABLE-AS-IS.

What held under both:
- the seam fix (claims 1 and 2), checked against quadrature over many windows and through `chart_side` on a real seam face;
- per-piece metering;
- `zero_settles` and the one ladder of rungs;
- every mutant they re-ran;
- no read changing sign on either corpus slice.

What did not hold: the fix pass created two regressions against `main` on honest faces, and the `Fold` reading is wrong in both directions.

This is the ONE list to act on: the orchestrator's adjudication of both delta reads. `docs/prompts/implementer-discipline.md` still binds you.

**Before anything else:**
1. Merge main into your branch.
2. Merge both review branches.
   - `boxfinish/review-collapsed-side-lever-1` @ `77236691ea` adds five rows in `spline_trim_review_rows.rs`. Two are green. Three are `#[ignore]`d and red at the head: `a_flipped_face_over_more_cells_than_the_tile_cap_is_refused`, `an_element_vanishing_at_one_corner_is_not_read_as_a_fold` and `a_fold_inside_the_tiles_on_a_collapsed_side_reads_no_side`.
   - `boxfinish/review-collapsed-side-lever-2` @ `d6b17a38b8` adds four rows in `spline_trim_area_rows.rs`. One is green: `boundary_past_an_open_channels_domain_reads_no_lever`. Three are `#[ignore]`d and red: `a_face_on_a_chart_of_more_cells_than_the_tile_cap_reads_its_side`, `a_face_along_the_far_side_of_a_chart_off_zero_reads_its_side` and `a_fold_in_a_tile_on_a_collapsed_side_reads_no_side`.

The same rules as last time apply:
- Keep every row.
- Fold rows that pin the same defect into one, keep the stronger, and say which you folded.
- Un-ignore each red row once its fix lands.

## Must-fix

1. **The tile cap must not cap the first tiling.** Both reads found this, and both demonstrated it.
   - `Tiling::of_chart` reads every overlapped cell through `Tiling::read`, which errs at `TILE_READS = 64`. A window over more than 64 cells therefore reads `NoLever` before anything is metered.
   - Both reads used a domed cube top in n × n cells. On 9 × 9 and 12 × 12 cells, `main` reads `Positive` and names the flipped top. The head reads `NoLever`, and the flipped top passes check 6.
   - That is the defect class this unit exists to close, newly opened for faces `main` decides.
   - The cap was asked for to bound quartering work. Make it bound that work only, for example as a budget beyond the first tiling, or one scaled by the cell count. The first tiling stays linear in the cells the window meets.
   - Both reviewers' many-cell rows go green.
2. **The `f64` reading must not lose a far-side face by one ulp.** One read found this and demonstrated it, with no counter from the other.
   - Fix item 10's outward rounding (`moved_out`, `spline_trim.rs:~1037`) is applied at `f64` too. Pieces are held about the domain's start, and `(d1 - d0) + d0` rounded up can exceed `d1`. `speeds_over` then reads the box as past an open channel's domain.
   - Knot domains [0.1, 0.7], [0.2, 0.8], [0.3, 1.3], [1.52, 9.3] and [-2.45, -0.63] read `NoLever` where `main` reads `Positive`, and the flipped top passes the gate. A simulation of the two float steps trips on 540 of 2009 two-decimal domains.
   - The module's posture at `f64` is "as if exact". The rounding was raised for `Interval`. Make the open-channel test not refuse a box an ulp past the domain at `f64`, by whichever means is sound at both scalars. Candidates are rounding outward only where the scalar encloses, or clamping a box to the domain on an open channel, where no part of a face lies past it.
   - Trace the [-2.45, -0.63] case. The reviewer saw it stay `NoLever` with the open-channel check off. Either fix it or say in the body what it is.
3. **A reading that runs out of budget is not a fold.** Both reads found this: honest walls read `Fold`.
   - Twelve reads on two honest slow-set rows end `Fold`, six each in `pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall_is_embedded` and `…::a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns`. One read shows each stopped at 61 reads, where the cap is reached (61 + 4 > 64).
   - Separately, a planar biquadratic patch whose element is zero at one corner only (no collapsed side) reads `Fold`. It read `Positive` at the previous head.
   - Two fixes, both needed:
     - Give the budget's end its own name in `ChartSideUnread`, distinct from `Fold` and from `NoLever`. Today both of those end "…or by `TILE_READS`", and a reader cannot tell a fold from a reading that ran out.
     - A `Fold` reading needs evidence of a sign change: a tile whose element is certainly of the opposite sign. A tile whose element only reaches zero is not that evidence.
   - Both reviewers' rows on this go green: the corner row, plus the two sweep rows read at the reviewers' ε with no `Fold` result.
4. **A fold beside a collapsed side must not read a side.** Both reads found this and demonstrated it.
   - A zero-element tile on a collapsed side is never taken as a fold's. Under the budget those tiles stay 1/16 of a cell deep, so a fold within that row is not seen.
   - Example: `x = (u - c)^2`, `y = u v` reads `Positive` for c from 0.02 to 0.3. A fan whose radius dips through zero near its apex reads `Positive` too.
   - These are not honest faces, and `main` exempted them. But your claim 3 says the reading exempts every region where `S_u × S_v` changes sign, and it does not.
   - Preferred: make the fold reading see a sign change inside the collapsed-side tiles. Item 3's evidence rule should help, since a certainly-negative tile anywhere is a fold.
   - If that is not in reach soundly in this PR, narrow claim 3 and the docs to what holds, and file a row (P2, on BOXFINISH) with both reviewers' fixtures. Leave the reviewers' fold rows `#[ignore]`d, each citing the row's id.
5. **The cap's row must hold the cap at the gate's opt level.** Both reads found this and demonstrated it.
   - `a_chart_with_no_area_element_is_exempt_at_a_bounded_cost` asserts a 2 s wall clock. With the cap removed it passes at opt-level 1 (0.38 s), so the row goes red only in an unoptimised build.
   - Hold the cap by a count, such as the reads made or the exemption's name from item 3, not by time.

## Fixes

6. **Structure.**
   - Two things are called collapsed sides (`spline_trim.rs:~1022`, `:~1485`): `geom_brep::chart_singularity::collapsed_sides`, which is band-decided and mapped by a hand-written match, and a local `collapsed_sides(cell, domain)` that tests exact equality. They are OR-ed together, and the `[bool; 4]` order is restated in five doc comments. Both reads raised this. Make it one notion with one order, or say in its doc why two are needed.
   - `Tiling::read_tile` returns `Option<(Tile, ())>`, a unit kept for the merged rows. Both reads raised this. Drop the unit.
   - `on_collapse` (`:~1283`, `:~1473`) rests on float `==` between a quartered tile's side and the domain's. It holds because a split keeps `r0`. State that where it is relied on, or carry the side as a flag rather than re-deriving it.
   - `Tile::anywhere` gives a stated tile an infinite rect. Every `of_tiles` row therefore meters each piece at the greatest stated speed and never exercises `speeds_over`'s choice. Give at least one of those rows finite rects.
   - `TILE_READS` also bounds the `shifts` loop (`:~1220`), an unrelated use. Give that its own bound, or say why one constant serves both.
7. **Docs and body.**
   - `NoLever`'s enum doc, `TILE_READS`' doc and `of_chart`'s `# Errors` must agree with items 1 and 3.
   - Correct claims 3 and 4. "No read in either corpus slice is `Fold`" held for the two slices you ran, and both reads found `Fold` one slice wider. Say which slices you ran after these fixes.
   - Re-measure the cost table at opt-level 1, as the gate builds.

## Before you report

- Run the `spline_trim::` rows, both review files, the `sweep` `pinned_corners*` slice and the step-import `all` slice. Read the old path beside the new as before, and give the counts.
- Run `live::tests::the_public_surface_door_is_read_only_outside_the_crate`.
- Push. Report with the head, what you did for each item, which rows you folded, and what you filed.
