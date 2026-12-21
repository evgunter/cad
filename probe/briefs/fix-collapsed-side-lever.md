# Fix list: a collapsed side reads its lever (PR 9698), after its review

You are the implementer of PR 9698 (`boxfinish/collapsed-side-lever`). Two reviews read the frozen head `891a4f3e68`. One is APPROVE-WITH-FIXES and the other NOT-MERGEABLE-AS-IS, and both have the same MAJOR. Both found that no honest body is refused, that no read changes sign, and that the tile bounds, Floater's bound and the layer-cake area floor hold under execution. This is the ONE list to act on: the orchestrator's adjudication of both reviews. `docs/prompts/implementer-discipline.md` still binds you.

**Before anything else**:
1. Merge main into your branch.
2. Merge both review branches:
   - `boxfinish/review-collapsed-side-lever-1` @ `75fc929ae8`: a new file, `crates/topo/src/spline_trim_review_rows.rs`, with 7 rows. One is `#[ignore]`d and red at the head: `a_window_past_a_closed_charts_cells_reads_under_its_true_width`.
   - `boxfinish/review-collapsed-side-lever-2` @ `ba3da7e3d9`: rows in `spline_trim_area_rows.rs`. Six rows; one is `#[ignore]`d and red at the head: `a_window_past_a_closed_charts_seam_reads_no_width_its_boundary_does_not_have`.

Keep every row. Fold rows that pin the same mutant into one, keeping the stronger, and say which you folded. A review row that a fix below turns red is the point of the row: change the code, not the row, unless the row asserted what the fix rightly changes, and then say so.

## Must-fix

1. **The length bound past a closed chart's cells.**
   - The defect: `Tiling::floors` folds the speed sups over the tiles only. `Tiling::of` makes a tile only where a cell overlaps the window. So where the loops' window runs past the knot domain of a closed channel, the uncovered part's AREA is held back (`uncovered`), but the boundary there is metered at the covered tiles' speeds.
   - One review: a chart closed in u, isometric over [0.5, 1], fast over [0.1, 0.3]. The reading is 0.277 where the true 2·A_m/P_m is 0.0035.
   - The other: a ten-cell tube with window [0.4, 1.3]. The reading decides `Positive` up to a band 80 times the true width.
   - Reach: it reaches `chart_side` on a real face. `spline_region_rows`' square tube, the face `u ∈ [0.9, 1.1]`, has one tile with `uncovered` 0.06 and reads `Ok(Negative)`. The number happens to hold there only because the tube is uniform.
   - The consequence is bounded (the sign is A's, so no honest body is refused and no wrong bit passes), but the PR states "a sound lower bound on the metric mean width" and "the reading stays sound there", and neither is true.
   - Fix: make the reading sound past the cells. The preferred way is the one `Trim::read_window` in the same file already takes: read the window through the closed channel's period, so every part of it is tiled by the cells it wraps onto. One reader of a window, one handling of a closed channel; today `read_window` takes the principal copy and `chart_side` takes the cover as is.
   - If that cannot be done soundly, refuse (exempt, named) where boundary runs past the cells, and say why in the body.
   - Un-ignore both reviewers' rows. Add a reading-level row that goes through `Tiling::of`, not a hand-built `Tiling`: one review notes the PR's window row checks `Tiling::of`'s numbers but never runs them through a reading.
   - Correct the doc and the body's soundness sentences.
2. **The PR's own row turns a slow-set row red.** `spline_trim_area_rows.rs:499` (`a_window_past_the_charts_cells_holds_back_what_no_tile_covers`) calls `body.face_surface(top)`. `live::tests::the_public_surface_door_is_read_only_outside_the_crate` scans the crate for that door and fails, naming this file. It is in the slow set (`.config/nextest.toml` ~1802), so the hosted run did not take it. Reach the surface the way the scan row permits.
   - After both merges, run that scan row and the topo slow rows yourself. The review rows may call the door too.
3. **A cap on tile work, read as a named exemption.** A chart whose element reads zero everywhere quarters every tile to depth 6. That is 5461 reads a cell, about 0.5 s a cell at CI's opt level and 33 s at 64 cells, and it then answers `NoLever`. The old path failed fast.
   - Every other work bound in this reader is a named cap read as an exemption (`AREA_PIECES`, `PIECE_VISITS`). Give tiles one, sized from the corpus: the slice's maximum was 21 reads, 24 ms.
   - Add a row that the cap exempts a chart with no element, fast.
4. **Folds are newly decided: say so, and say why the sign stands, or exempt.**
   - On the base, a zero arm in any cell exempted the window, so "S_u × S_v keeps its direction over the region" was enforced de facto. Now a region containing a fold reads a side.
   - Both reviews show it: x = (u − 0.37 − 0.2v)², y = v reads `Positive`; a bilinear bow-tie and `cube_topped_by(folded_top())` were `NoLever` and now read `Positive` at three ε.
   - Neither review could build a valid face where the chart's sign and the material side disagree. Neither checked whether a folded face is refused elsewhere.
   - Decide, with evidence: either an argument in `chart_winding`'s doc that the decided sign is the face's side even across a fold, or an exemption where the region crosses a fold (named, with a row).
   - The body states the reach either way. Today `Tiling`'s doc says a fold "costs only the tiles that touch it", and the body says nothing.
5. **Quartering serves the margin.**
   - Today a tile is quartered only where its element reads zero (`element > 0`). A tile with a tiny positive element at depth 0 is never quartered, and tiles deepen in lockstep with piece halving whichever of the two left the margin undecided.
   - One review: on its slice, 6 reads go `NoLever → Undecided` at the run's ε (each one cell, one tile, depth 0), and 66 of the 147 former `NoLever` reads are `Thin` or `Undecided` at ε 1e-6.
   - The same family, from the other review: one global sup ceiling over the whole boundary replaced one global inf floor. So a single fast tile meters all the boundary. A curved rational patch reads 0.0017 against a true 0.97, and so does any face with one stretched cell.
   - Quarter the tile that costs the margin, by element or by speed, rather than only zero-element tiles. Meter each boundary piece at the speeds of the tiles it crosses, if that is in reach.
   - If a part is not in reach in this PR, file it as a row (P2, on BOXFINISH) with these numbers, and scope the body's "every read decided" to the slice it was measured on.

## Fixes

6. **Structure.**
   - `CHART_HALVINGS` (`spline_trim.rs:888`) and `TILE_DEPTHS` (`:964`) are parallel arrays "one per rung". They are joined at `:~1235` by `position(|&r| r == rounds)` and an `unreachable!`, so a rung added to one indexes past the other at run time. Make them one array of rungs.
   - `rect_area`'s `side` closure (`:967`) duplicates `area_terms`' (`:~1160`). Keep one.
   - `Tiling::isometric()` is one tile of area zero that holds any region, so every row through it runs with the hold-back switched off and never exercises B_t. Make it tile its window, or move those rows onto a real tiling.
   - Optional, taste: `Tile.area: Interval` beside `uncovered: f64`, and `floors()` returning bare `(f64, f64)` pairs.
7. **Docs.**
   - `NoLever` (`:868-874`, `validate.rs:~1679`) no longer names its causes. List them: no positive tile, a speed unbounded, a window over no cell with area, a cell that is no surface, and the cap from item 3.
   - `Thin` (`:875`, `validate.rs:~1682`) says "the region is thinner than the band", but only the bound is. The rational 1 m patch reads `Thin` at ε 1e-3.
   - `Tiling::of`'s doc (`:1000-1019`) omits its third `None`.
   - `deepen`'s "the tiling as it was" (`:1071-1073`) describes state that has already moved and that the only caller discards.
   - `side_reader.rs:764` still lists "every wall with a collapsed side" among the spline reading's exemptions and cites the row.
   - `crates/topo/README.md:58` still describes metering "the window's arms" and the area "metered to a length".
   - One review notes that several places cite an exemption class by its row. Grep for the row's id and fix each.
8. **The body.**
   - "The scalar's point values": at `f64` the tile reading is `chart_stretch_inf`'s hull bound over the restricted cell, rounded to nearest, which is the same door the old arms read.
   - Claim 9's gauge: the critique holds for a least-singular-value arm. The merged arm was `spline_chart_arms`' skew-discounted one, per cell, and on one review's strip chart it read 9.9e-8 against a true width of 0.019, not 0.5. Say what was measured on the merged code.
   - "None was built" for the element-`hi` and sup-`lo` mutants: rows are now built, from the merge.
   - State the still-exempt class's cost alongside the corpus cost table.
   - The RESTFRONT row's "0 reads over the `sweep` fast set after it" is a measurement in a tracker row that nothing re-takes. Make it a dated observation naming the head, or drop it.
9. **Mutants.** After the merges, report a table (mutant → rows red under it) for:
   - your M1–M9;
   - largest-element `t` with another level's hold-back;
   - sups over the `≥ t` tiles only;
   - uncovered area skipped at `Interval` only;
   - element `hi` for `lo`; sups `lo` for `hi`;
   - drop the ±B_t sign;
   - item 1's seam metering removed; item 3's cap removed.

   Every one must be red under a topo row, not only a sweep row. M7 and M8 were red only under the sweep wedge row, and one review has pushed a topo row that quarters a tile.
10. **The window's shift at `Interval`.** `window = reach.shifted(ou, ov)` is a plain `f64` add at `Interval` too. One review flagged this, unsure. Check whether the shifted window still holds the region, and round it outward if not.
11. **Residue to file** (one row each, on BOXFINISH, `cost` as you judge):
   - `crates/geom-brep/src/curve_face/spline_face.rs:423` reads `stretch_floor(` directly over the whole sheet ("zero where none certifies"), beside a windowed sup. Your sweep's pattern could not match it. Follow it to a verdict if that is cheap; else file it.
   - The five topo rows one review saw fail in a single-process run of the whole binary (K-record counts, a seeded search, a tolerance row). They make no spline side read. Run them as nextest does, separately. If they are red there on the merge base, file them; if they are red only in one process, say so in the body and file nothing.

## Left as notes (no change asked)

- The layer cake in place of per-cell clipping: an improvement, kept.
- `element > 0.0` is a raw compare on a nearest-rounded floor. It is harmless, since a noise-sized t gives a margin inside the band. Item 5 may change the gate anyway.
- The `a_lofted_lens_blade_certifies_its_sign_and_its_number` red on the merge base is main's. It is filed (`work/green/a-lofted-lens-blade-row-fails-in-a-release-build-and-no-row-holds-it.md`); cite it in the body's list of main reds.

When done: push, give the head SHA, the table of item 9, the corpus re-take (the reads by outcome, base → head, and cost), and what you filed. The two reviewers then read the delta.
