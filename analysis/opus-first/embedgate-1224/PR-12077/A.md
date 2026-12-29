# Review report, PR 12077

**APPROVE-WITH-FIXES.** No crossing pair was certified, and none of the bodies I ran with the change off and on got worse. The fixes are two tracker rows that this PR makes untrue, a wrong statement in the new P1 row, and two gaps in the unit rows.

## Findings

**MINOR 1. The PR cures an open tracker row and doesn't say so; a second row goes stale.** Sure, run.
- `work/embedchart/two-smooth-loft-walls-are-refused-departure-where-the-seam-between-them-is-cut-in-two.md` is this same defect. Its unit is "two spans of … one spline carrier".
- I rebuilt its elbow, tilts 0 and 0.3, each of the four seams cut at 0.4. Change off: all 8 refuse `Departure` in 715 to 1,182 splits. Change on: all 8 are `Embedded`, in the whole body's own 238 and 565 splits.
- I asked these through `Geometric::fixture`, because tier 3 now refuses the hand-cut vertex as mergeable. Cuts at 0.5 and 0.7 were not run.
- `work/embedwalk/the-injectivity-certificate-has-no-arm-for-a-turned-seams-pieces.md` says `rectangle_to_split_circle(-30.0)` is refused. The PR's own new row pins it `Embedded`. Its cap-against-wall part still stands.

**MINOR 2. The new P1 row's cause is wrong where it says "That pair is grown and not parted"** (`work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md:49`). Sure, run.
- I traced `injective::strip` on the row's three bodies. It is never asked for `3v1/4v1` or `3v1/6v1`. Its only two calls are for other pairs.
- The walk calls `strip` only for a routed pair, one whose `Near::of` is empty (`clearance.rs:4270-4340`). These cells are near the shared edge, so they are read on their own cells alone.
- The rest of the row holds. The refusals are the same with no turn, `3v1` is presented with no zero, and the last cells sit about 6e-5 by 5e-5 from the point.

**MINOR 3. `two_walls_that_cross_beside_the_turn_are_never_parted` stays green when the sign is read along the strut alone** (`spline_seam_rows.rs:294`). Sure, run.
- I mutated the graph's sign (`leaves_by`) to read each wall only beside the strut. All 14 seam rows stay green.
- By inspection, the curl also turns `heading` round, so no useful graph is built and the row never reaches the sign. The row may go red if the heading is narrowed as well; I did not run that.
- The gap is real: under the same mutant my random walls certify 13 crossing pairs in 800 cases, some crossing far off the strut. No row here pins the sign over the whole cell for a crossing. The fold row does go red when the sign is read at the cell's middle.

**MINOR 4. Two conditions of the new code have no row.** Sure, run.
- *"Each edge runs on from it"* (`one_spline`, `injective.rs:31429`). With it dropped, all rows pass, and an edge run back over the other is taken with span `(0, 0.1)`. This is the condition behind "the spans overlap nowhere".
- *`on_edges`* (`:31409`). Dropped there and in `Along::under_graph` together, the new rows, the circle seam rows and the edge-piece rows all pass. The code is right, but nothing here holds it.

**NOTE 5. Stale lead sentence** (`injective.rs:31245`). `graphs_of` still opens with "of two that are arcs of one circle". Sure, inspection.

**NOTE 6. "Both spans hold one parameter" is looser in code.** Two equal brackets pass, one 2e-3 wide included, while `one_value` says two like brackets are not one value. I found no wrong certificate: a side's cover is read separately. Sure on behaviour, likely on harmlessness.

**NOTE 7. Valid bodies that still refuse.** Run.
- The dart whose corner stops 1e-7 or 2e-8 short of the opposite corner spends the pair budget, on `5v1/6v1`, in about 110 s.
- The rectangle to a circle at phase -0.01 spends it on `5v1` against itself, in 55 s.
- I did not get change-off numbers for these three.
- A bent dart at `Interval` does not build at all, before this question is asked.

## The claims

1. **One carrier.** Refused: a one-ulp overlap, a run back, spans running down, no width. Taken: a closed spline cut in two. By inspection that is safe, since the graph over the whole loop can only fail to build.
2. **Zero over both.** Holds. The proof rests on each side lying on shared edges, so a graph longer than either side does no harm. Sides on the lower piece only, on both, and either side of V all read rightly.
3. **Crossings.** 1,500 random wall pairs at ε 1e-9 and 1e-6, checked against a closed-form crossing test: 214 cross, by under 1 ε to much more, above V, below V, both, or at V. None was certified. Near-flat valid walls were parted 375 times of 375. Ten aimed crossings, above or below V only, also refuse.
4. **`m`.** It is read at the middle of the piece and only chooses a separator. The sign over each whole rectangle decides, so a large turn cannot certify wrongly. The body's argument explains why it works, not why it is sound. Walls going from 0° to 180° within one cell refuse. Walls a constant 1e-12 rad apart are certified, as `sign_on`'s no-band rule intends.
5. **64 parts.** Lower pieces from 0.4 down to 1e-10 against a long upper one, cells of 1e-2 to 1e-6: all parted. Two near legs: by inspection only.
6. **Circles.** Unchanged, by inspection: `one_spline` answers `None` and the old condition remains. The circle rows pass at all three ε.
7. **Reverse and scalars.** Edges listed either way, faces reversed, either face first: parted. The dart is embedded at `Interval` (1e-9), posed, mirrored and upside down. At 1.37e-12 `Interval`, tier 3 refuses it first.
8. **Bodies.**
   - 16 dart variants are embedded at all three ε, at the same splits.
   - The plain dart takes 817 splits and refuses with the change off, and 38 with it on, as claimed.
   - Six other circle phases are embedded.
   - A loft whose walls pass through each other is still `Crosses`.
   - I could not build a loft with walls slipped 1.5 ε beside the turn: the loft door refuses first. That case is covered at unit level only.
9. **Mutants.** Red as stated: change off, span cut at V, vertex, parameter, net, bracket, one edge listed, sign at the middle. Green: MINOR 3, MINOR 4, and dropping the `one_side_edge` clause, which looks like a choice of graph and not soundness.
10. **Slow list.** The new entries are consistent with the times I saw.

## Ratings

- **Idiom and structure: 4.** One `Seam` type serves both carriers, and `same_content_by` is reused, not copied.
- **Test quality: 3.** The rows are closed-form and most go red as said. The crossing row does not reach the sign, and two conditions are unpinned.
- **Honesty of docs and comments: 4.** Limits are disclosed well. The P1 row states a cause that did not happen, and two related rows were missed.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Q4, matters most, sure.** MINOR 1 is probably a class. Look for other rows that say "two shared edges", "no graph" or "turned seam".
- **Q1, likely.** `lists_both` and the spline closure in `seam_of` are two rules for "this side lies along the pair's edges", and `graph_pieces` asks `lists_both` again when the piece grows. On a spline that second ask is always false, silently.
- **Q7, likely** (`:31415`). The `span.is_none() || one_side_edge(..).is_none()` clause orders two readings inside a predicate about edges. `graph_pieces` already orders its choices by `or_else`, so a reader has to work out why this one is here.
- **Q2, unsure.** The "crease that turns" paragraph in `graphs_of` is longer than the code it covers. It argues from headings, which choose the separator, and not from the sign that proves it.
- **Q5, unsure.** `Seam.span` being `None` means "circle", by comment only.

## Not checked

- The PR's 432-test off-and-on comparison, clippy, gates, and the slow sets.
- `a_tilted_d…` and the merge lane's bodies, other than the pointed-wall shape.
- Two near legs beside V, run.
- Spline nets held in brackets at body level.

The clone is back at the frozen head, clean. My tests, mutants and outputs are `r12077*`; the build directory is deleted.
