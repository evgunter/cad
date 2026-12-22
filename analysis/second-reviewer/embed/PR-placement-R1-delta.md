PLACEMENT DELTA 4ed2a9380a

**Verdict: CLOSED.** Every finding of mine and every taken brief item is closed in the tree at 4ed2a9380a. Nothing new rises above NOTE. What is still open is outside the tree: the PR body (as I last read it, before the pause) still carries the old timings (0.86 / 1.09 s), "The author's mutants M4, P1 and P2 are caught" with no definition, and "reads" wording; it has to be rewritten from the fix-pass report before merge.

## My findings
- **MINOR 1, `Near`'s contract: CLOSED.** `near_region_lifted` now refuses a piece not shown within `within` of the carrier (`piece_off_carrier`). Both my probes on this head: the arc standing on the plane twice reads `Undecided` from either end (was `Outside`); `probe_placement_shapes` 18/18, the slanted piece and the piece half a unit over the plane now `Undecided`. The committed row `a_set_about_a_piece_that_leaves_the_carrier_is_undecided` goes red under my new switch `M_NOPREMISE` (the check skipped).
- **MINOR 2, the stand-down: CLOSED.** Ran the pyramid row on this head: ε = 1e-10, 1e-11, 1e-12 at f64 green with no slot stood down; at Interval green with s = 1e-6 / s = 1e-5, 1e-6 / s = 1e-4, 1e-5, 1e-6 stood down. With the stand-down lifted (`P_NOSTAND`) Interval is red at 1e-10 (s = 1e-6) and 1e-11 (s = 1e-5), so the law stands down exactly the red slots and no more on that diagonal. Default ε, Interval: green with s = 1e-6 read.
- **MINOR 3, surviving mutants: CLOSED.** On the unit's 30 rows:
  - `M_HIGH`: RED `a_set_whose_piece_comes_within_the_stops_error_anywhere_is_undecided`.
  - `M_NOOFF`: RED the same row.
  - `M_NOHULL`: RED `a_part_square_to_the_plane_and_a_point_are_cleared_by_their_projection`.
  - `M_NOGATE` (the check now inside `by_projection`): RED `the_projection_is_not_read_where_the_trim_distance_is_inside_the_band`.
  - `M_NOPROJ`: RED the square-part row, the hand-square row, both pyramid rows.
  - `M_INSIDE`, `M_UNDEC`: RED `a_straight_part_beside_a_plane_face_is_read_by_its_projection` (still the stub row only; argued down in the brief, and the placement's own `Inside`/`Undecided` are pinned directly on the cube now).
  - `M_NOREACH`, `M_SKIP1`: RED the margin row and the shapes row. `M_NOERR`: RED the shapes row.
  - `M_ONEDGE`: survives, as declared; the arm is now one explicit `Undecided` in `witness`.
  - The neck row's false "red where" is gone.
- **MINOR 4, M4/P1/P2: CLOSED in the fix report** (noreach, noproj, inside; all red above under my equivalents). OPEN only in the PR body.
- **MINOR 5, timings: CLOSED.** `.config/nextest.toml` reads 1.37 / 1.16 / 0.43 / 0.37 s, which is what I measured on the frozen head (1.36 / 1.13 / 0.41 / 0.36). OPEN only in the PR body.
- **Claim 1 NOTE (`trim_low − miss`): CLOSED.** The doc states it and why it is sound against the band.
- **Claim 2 NOTE (the projection's rounding outside the set): CLOSED,** better than asked: `by_projection` reads the set at `within = piece_off_carrier(projection)`, which bounds the off-plane offset at both ends, not only at the middle.
- **Claim 7 NOTE: CLOSED in the rows** ("a new means under the sentence"). DESIGN untouched.
- **Roster NOTE: CLOSED.** `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` is green against 4ed2a9380a's source.
- **Style:** one `witness`, one `foot_station`, one `one_disc_radius`, `stop_clear` takes the reach, stubs say why at the arm, `NEAR_CUTS` says what spends it, the audit has `cell_region_near_gap`'s line, the module doc names the second reading: all CLOSED. `RegionAsk: Copy`, the square row's own crossing test, the unpinned `Bounded` arm, `by_placement` after `by_projection`: argued down, untouched, with the one sentence on the sliver row as the brief asked.

## Brief items
1 CLOSED (above; `onedge` by the explicit arm). 2 CLOSED. 3 CLOSED. 4 CLOSED. 5 CLOSED. 6 CLOSED. 7 CLOSED. 8 CLOSED. 9 CLOSED. 10 CLOSED as reported; I did not re-measure cost. 11 CLOSED.

## The six checks you named
- **`piece_off_carrier`: sound from above, by inspection.** A point: the certified high end of |distance| over its box. A line beside a plane: the greater of its two ends; the signed distance is affine along each selection of the interval line, so its magnitude peaks at an end, and the ends' enclosures hold every selection's ends. Anything else: the cover's ball, centre's distance plus radius, the distance being 1-Lipschitz. `None` (so `Undecided`) wherever a bound does not certify. Exercised by both arc rows and the slanted-segment shapes.
- **The stand-down's law:** as under MINOR 2.
- **`witness`'s OnEdge argument: answer sound, sentence slightly too strong (NOTE 1).**
- **The band premise inside `by_projection`:** first clause of its guard, pinned (`M_NOGATE` red). The caller keeps its own check for `by_placement` only, which is right.
- **`one_disc_radius` through the certified bracket:** a reach whose enclosure does not certify now gives `None`, where `carrier_reach` read the structure bracket; both callers fall to `Undecided` / the cells on `None`. The safe direction; a plane stays unbounded.
- **`clear_at_band` and the roster:** `Ball::clear_as` and `stop_clear` both forward to it; the roster carries `NameCarrier::Call("clear_at_band")` and the `FORWARDS` site line; the roster row is green.

## New, all NOTE
1. **`witness`'s doc (`cell_region.rs`, above `fn witness`)** says a door answer on the trim "contradicts step 1". Step 1 puts the station past each stop's *own* error, while `placement_band` places it at the *worst* error of all stops, so with mixed errors `OnEdge` can be an honest answer, not a contradiction. `Undecided` is the sound answer either way; only the reason is overstated. Doc only. (`placement_band`'s older doc makes the same step.)
2. **The stand-down's diagonal sits on an exact float equality.** `1e-6 * 1e-9`, `1e-5 * 1e-10`, `1e-4 * 1e-11` and `1e-3 * 1e-12` all evaluate to exactly `1e-15`, so `s * eps < 1e-15` is false and those slots are read. An ε spelled a hair under (9.99e-10) would stand down s = 1e-6 at Interval, the slot the PR exists for. The limit is ten times over the first red, so this errs toward standing down, never toward red. Test hygiene only.
3. **The P3 row's table** leaves ε = 1e-9, s = 1e-6 as "—"; the row reads that slot and it is green (my default-ε Interval run).
4. **`a_set_about_a_piece_is_placed…`'s raised piece is now read at 3ε** for a 2ε height, because `1 + 2ε − 1` rounds over 2ε. Correct under the premise; it shows the premise is strict to the last bit, which the next unit (pieces read at their height) will meet again.

## What I ran
On my probe branch `embed/placement-review-e9e357` @ cf97b1c209 (4ed2a9380a merged in, its sources taken whole, my switches and two probe rows re-applied; pushed, no PR). Gate env, opt 1, one build of `topo --lib` and one of `topo --test all`.
- Both probe rows; 13 switches (`NONE`, `M_HIGH`, `M_NOOFF`, `M_ONEDGE`, `M_NOHULL`, `M_NOGATE`, `M_NOPROJ`, `M_INSIDE`, `M_UNDEC`, `M_NOREACH`, `M_NOERR`, `M_SKIP1`, `M_NOPREMISE`) over the 30 rows of `cell_region::margin_rows`, `clearance::part_distance::rows` and `rest_rows` (less the timing and measurement rows); baseline all green.
- The pyramid row at ε ∈ {1e-10, 1e-11, 1e-12} at both scalars, and at 1e-10 and 1e-11 at Interval with the stand-down lifted.
- The roster row against a checkout of 4ed2a9380a.
- The five new rows alone: 0.00 to 0.05 s each (the shapes row 0.01 to 0.02 s over three warm runs).
Read only: the fix report, the brief, the delta of `cell_region.rs`, `part_distance.rs`, `rest_rows/rows.rs`, the roster, the nextest comment, the P3, closed and sliver rows. Not run: clippy, fmt, gates, rustdoc, the ci sets, cost; hosted CI not read. Main's two merges not reviewed.
