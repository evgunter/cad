
**Verdict: NOT-MERGEABLE-AS-IS.** With the next edge starting exactly at the vertex, the new rule closes the hole. When the start is one rounding below the near side, the PR's own crossing bodies are certified again: all 92 of 92, up to 76 ε deep. Nothing is worse than at the merge base, but the P0 row should not close on this.

"Rule off" is `off_the_near_side` returning true, which is the merge base's behaviour. Everything ran at ε 1e-9 unless I say otherwise.

## Findings

**MAJOR 1. A next edge that starts a hair outside `R` is never read, and the fold-back is taken.** `injective.rs:20262`, `24433` (`walk_from_vertex`), `24984`. Sure, demonstrated.

- `graph_read` widens the cell to the read edge's vertex point, and to the next edge's start only if that edge is straight or `one_run`. For a curved one, `on_vertex` allows a start up to ε off, so it can lie outside `R`.
- If the edge then leaves away from `R`, no piece meets `R`. The walk answers `Holds` without reading a side, and the new check passes every piece through `!meets_rect`. Both guards of the path argument are vacuous.
- The doc says "The vertex is in `R`, so the edge is no nearer to that side than there". That holds for the vertex, not for the edge's start.

The PR's 192 poses, with `O`'s start moved along the chart's `v`; 92 cells hold the corner alone, all crossing over 3 ε deep:

| start's gap | rule off, certified | this PR, certified |
|---|---|---|
| 0 | 42, to 23 ε | 0 |
| −1.2e-11 ε (one rounding) | 92, to 76 ε | **92, to 76 ε** |
| −0.1 ε, −0.5 ε | 92 | **92** |
| −0.9 ε | 86 | **86** |
| +0.5 ε | 42 | 0 |

Each count is the same in both orders.

My presentation oracle, with the start up to 0.9 ε off in any direction, 2,000 draws:

- 165 of the PR's 686 fold-backs leave out face, up to 686 ε deep. With the rule off it is 166 of 688.
- At 1e-6 and 1.37e-12, on a steep-corner draw set of 1,500, it is 25 holes each, against 34 with the rule off.
- Length does not limit it: next edges of 300 to 20,000 ε give 77 holes in 426 fold-backs, the same with the rule on and off. None of 48 long crossing pairs was certified, though.

There are two forms. The start can be below the near side. It can also be off sideways, past the vertex's column, so that a reflex corner is never seen to be reflex. Refusing only a start below the near side still left 47 holes of 91.

As a trial I refused the fold-back unless the start lies in `R` on both axes. That gave 0 holes in 1,000 draws and 0 of 92 pairs at every gap. It lost 198 sound fold-backs. Widening the cell to the start, as is done for a straight edge, may cost less; I did not try it.

**Real bodies have such gaps.** I logged the fold-back's asks in `sweep`'s `a_square_cornered_loft_cut_and_set_in_a_plate_is_embedded_in_every_pose`, for its first 500 s:

- 116 of 232 asks had a non-zero start-to-vertex gap, mostly 1e-18 to 1e-17 and up to 5e-13 in the chart.
- In 3 asks no piece of the next edge met `R` at all, though the vertex was in it.
- In none was the start below the near side.

I have no falsely embedded body.

**MAJOR 2 (tests). Two of the six rows do not go red for what they say.** `fold_near_side_rows.rs:423`, `:445`; PR body, "Rows". Sure, demonstrated.

- `a_next_edge_up_from_the_near_side_is_folded_back` stays green with "rises" dropped.
- `a_next_edge_that_levels_off_is_folded_back` stays green with "past the band" dropped.
- In both, the fold-back is then refused and `next_edges_columns` presents the cell in another frame. The rows assert only "certified" or `is_ok()`.
- That reader is already in the merge base.

**MINOR 3. Several mutants survive every row.** Sure, demonstrated.

| mutant | rows red | my exact-start oracle |
|---|---|---|
| rule off | 2 | 32 holes in 110 |
| undecided passes | 2 | 32 holes in 110 |
| drop "rises" | 0 | sound folds lost |
| drop "past the band" | 0 | sound folds lost |
| drop `end.away()` | 0 | **16 holes in 90** |
| forget pieces after the first | 0 | no change |
| swap near and far | 0 | no change |
| "rising" not latched | 0 | no change |

- The `end.away()` mutant matters most. Every next edge in the file starts at the vertex, so `End::Finish` is unpinned, and getting it wrong reopens the hole.
- "Forget the later pieces" would be unsound for an edge that rises and then curls out of the near side. I neither drew such an edge nor found a row for one.

**NOTE 4. With an exact start the rule holds.** Demonstrated.

- 4,000 general draws: 679 fold-backs, 0 holes, 5 sound ones lost. Rule off: 687 fold-backs, 3 holes.
- 1,500 steep draws: 78 fold-backs, 0 holes. Rule off: 110 fold-backs, 32 holes. The counts are the same at 1e-6 and 1.37e-12.
- 1,500 random crossing pairs, any lean, in both orders: 0 certified. Rule off: 6.
- The draws cover the face on either side of the curve, both column axes, both edge directions, and reflex and convex corners.

**NOTE 5. The rest of the argument, by inspection.** Likely.

- A third edge or another loop is stopped by `beside.is_empty()`. The next edge's far end in reach is refused by `clear`. The shared edge coming back is stopped by `apart`, and the next edge re-entering by `gone`.
- A chart with a periodic axis never reaches the fold-back, so `next.k` is always zero there.
- For a clip past the vertex's column, the kept strip is still in `R`, so nothing is dropped early.
- `per_unit` is right for both column axes as a first-order distance. A degenerate chart gives an unbounded or zero lower end, which refuses.
- Refusing is on "not decided", not on "near".
- The first leg does come from the walk at the same `R`, except in the vacuous case of finding 1.
- The straight arm looks sound. It needs `Leaves::Face` and no onward step, and its cell is widened to the edge's end.

**NOTE 6.** The work file (`status: closed`), the PR body's opening "This fixes it" and the `graph_read` clause at `:24928` all claim the closed form. They need finding 1's condition, or an open row for what is left.

## Ratings

- **Idiom and structure: 3.** A small, readable function, placed well. It repeats the piece walk that `leaves_curve_as` has just done, with a different notion of "meets".
- **Test quality: 2.** The crossing rows are strong. Two of the others cannot fail for their stated reason, and no row has a gap or an `End::Finish` edge.
- **Honesty of docs and comments: 3.** Limits and watches are disclosed candidly. The two "Red if" lines are false on this head, and "the vertex is in `R`" hides the gap.

## Style

- **Q1, matters most (likely).** `off_the_near_side` is a second walk of the next edge's pieces from the vertex, beside `walk_from_vertex` (`:24433`). It has its own order, no halving, and its own rule for a piece outside `R`. `NextAt::of` is now computed a third time for one corner. The two walks share the blind spot of finding 1.
- **Q2 (likely).** "`R` lies where the edge starts" is an invariant kept only in prose. The comment at `:24984` says outright that the cell is not widened for a curved edge, without saying what then holds the start in `R`.
- **Q3 (sure).** `presented()` returns `is_ok()` for a cell that several readers can present. The class is any row in `presentation_rows` that asserts "presented" or "certified" to pin one arm. `curved_fold_rows.rs` checks the zero and rectangle instead. I would look for others written before `next_edges_columns` existed.
- **Q4 (likely).** `next_edges_columns` takes over where the fold-back refuses, and the new rows' docs do not account for it.
- **Q6 (unsure).** "Not shown: a whole body falsely embedded" is disclosed but not scheduled.
- **Q7 (unsure).** The three tuple-packed parameters of `off_the_near_side` are hard to read at the call. `if !meets || rising { return true }` hides two very different reasons for passing.

## Not checked

- Box-valued bodies at `Interval`, meaning control points with width.
- A sheared, creased or degenerate chart under `per_unit`; my oracle's wall is flat with a square chart.
- The straight fold-back by running it.
- The PR's 1,132-fold oracle and its split counts.
- The turned-axis path.
- The rest of the `sweep` test after 500 s.

