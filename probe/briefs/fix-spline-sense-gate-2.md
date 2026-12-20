# Fix list 2: check 6 reads spline faces (PR 9650), after the delta reads

You are the implementer of PR 9650 (`boxfinish/spline-sense-gate`). Both delta reads of your fix pass (frozen head `07c9569ec6`) are in. Both are APPROVE-WITH-FIXES, with no MAJOR, and both confirm that no honest body is refused and that the metered side is sound. This is the ONE list to act on; it is the orchestrator's adjudication of both. `docs/prompts/implementer-discipline.md` still binds you.

**First**, merge main into your branch. Then merge `boxfinish/review-spline-sense-gate-1` @ `6970bb366e` (07c9569ec6 plus one commit). It adds:
- topo `spline_trim::area_rows::a_bodys_face_is_thin_where_the_band_is_wider_than_its_width_in_metres`: green at the head, red with the lever 10⁶ too large and with the perimeter 10⁻⁶ too short;
- sweep `pinned_corners_build::each_wall_of_the_wedge_flipped_alone_is_refused_at_the_sense_gate`: `#[ignore]`d and red at the head (walls 3v1 and 5v1 are unread, and each reports `Ok(())`).

Keep both rows. The wedge row stays ignored, and its ignore reason names the row item 1 files.

## Decision: the collapsed-side gap is filed, not closed here

The lever is read over the loops' window. On a spline wall with a collapsed side, the window reaches the collapsed side, the arm there is zero, no lever gates, and the face is exempt (`NoLever`), although its chart area's sign is certain. Every such wall read and agreed at `76def5740f`. Now each is exempt, so a pinned-corner or lune wall with its bit flipped passes check 6. Both reviews DEMONSTRATED this; one has the wedge as a reproducer. It is a coverage loss, never a refusal, and main reads no spline face at all. So it does not hold this PR, but it is the largest exempt class in the corpus and has to be on the board by itself.

1. **File it as its own work row** (`python3 scripts/work.py new … --kind issue --program boxfinish`), not as a bullet in RESTFRONT's closed-channel row. Its body:
   - the cause, with `file:line`: `window_arms` / `spline_chart_arms`, and the `NoLever` return in `chart_side`;
   - the measured size: 31 `NoLever` reads in 10 rows of `pinned_corners_build` and `pinned_corners_at_the_loft_door` over the whole sweep fast set, all honest. One reviewer's wider slice counts 139 over 18 rows, including `a_wall_against_itself_at_its_collapsed_side`; give both and say what each covered;
   - the wedge row as its reproducer;
   - what would close it. The lever has to stop being one global floor that a zero arm at one point of the window discards. For example: meter the area and the perimeter per cell (a lower bound on the metric area summed over the cells the region crosses, an upper bound on the metric perimeter summed over the pieces), so a vanishing arm at the apex costs only its own cell. Say that this is a means, not a ruling.

   Then remove the `NoLever` bullet from RESTFRONT's closed-channel row, or point it at the new row. Correct that row's "the practically large class" and its "by how large they are in practice" ordering: the winding class has 0 honest reads in every corpus measured.
2. **Point the docs at it.** `side_reader::SIDE`'s doc and the closed-shell-role row both say "each arm's exemptions". Make them say that the spline arm's exemptions include every collapsed-side wall, and name the new row.

## Fixes

3. **Cap the ladder's total work per face.** The counts are now per curved piece (16, 128, 1024, 8192), with no total cap; the old cap was 4096 pieces in all. A face that stays in band to the last rung cuts every curved piece 8192 times: seconds per gate call for a 100-piece curved trim. Restore a total, on the scale of the old one, past which the face reads `Undecided` (exempt). Keep one reader per number. `halvings(pieces)` now reuses the planar ladder's pieces-per-edge counts as halvings per chart piece; give the chart ladder its own named counts, or say in its doc why one constant serves both. Add a unit row that hits the cap and reads `Undecided`.
4. **The mutant table.**
   - Re-run, with the merged lever row, the three mutants that make the lever too large: the lever ignored (1.0, `NoLever` bypassed), the lever × 10⁶, and the larger of the two arms in place of the smaller. Report what reds each.
   - If any stays green, the body says why: an in-band wall cannot be built through loft, since the loft door refuses the section at the same mean width (`LoopOrientation`, margin 6.5ε).
   - "Rings dropped" is sound for the sign only. Dropping rings takes area off A and adds to P, so the margin with rings is smaller. A thin frame is `Thin` with its ring and definite without it, so the mutant refuses a flipped thin frame that the code exempts. That is a wrong-sense face, never an honest one. State it that way.
   - The halved-lune argument holds for n = 3 and n = 4 as well: the halved bound is still the whole box, which holds the hull. Say so.
5. **The body's numbers.**
   - The corpus counts do not add: 974 + 21 + 13 = 1008, against "1,009 face reads". Fix them.
   - "Moved from read to exempt: the 6 NoLever reads" is a name-filtered slice. Give the whole-fast-set count (item 1).
   - Also list the honest `Undecided` reads that moved: `bool6r1_probes::the_two_section_slab_margin_is_the_step_itself` has 8 (lofts K·ε tall; all 12 of its reads agreed at `76def5740f`). These are the band's posture and correct.
   - The thin-triangle row accepts `Thin | Undecided`, but the body says it "asserts `Undecided`". Make the two agree.
6. **`ChartSideUnread::Chain`.** `chart_side` returns `Chain(SplineTrimGap::NoCells)` where the chart's Bézier cells do not cut (the `bezier_cells(..).ok_or(..)` line in `spline_trim.rs`). Name it in `Chain`'s doc and in `CurvedSenseInverted`'s list.
7. **Style.**
   - `loop_winding.rs`'s module header lists the sites that ask the predicate by name ("one home is what keeps them from answering about different carrier sets"). Add the chart reader.
   - `bool_ring_run_winding` records two differently metered margins (a plane's 2A/P in metres, a chart's 2A·lever/P) under one K-stats key. Split the key, or say in the key's doc that both are metres.
   - QUAD's row names three homes of the sign. Add the pair that is still spelled twice: `loop_winding`'s `SegmentQ::term` and `spline_trim::area_terms`, each with its own lune bound. Note the Floater length bound (`spline_trim.rs` ~1039) as its only user.
   - `area_terms` reads `points[1]` under `degree < 2`. A one-node piece would panic there. Make the precondition fail loud with a named error, or show it cannot arise, in its doc.

## Not asked

- The lever's window reaching past the knot domain on a closed chart (by inspection, unsure, not exhibited): it can only move a face between read and exempt. Note it in the new row as a second way the lever can be lost. Do nothing else.
- The slow set re-run: run it once on your final head if the hosted run does not.

## Report

Send the orchestrator:
- the head;
- the hosted run;
- the mutant table;
- the new row's path;
- one line per item: DONE, PARTLY (and why), or DECLINED (and why).

Then hold. Both reviewers take a last look at your head.
