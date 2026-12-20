9647 DELTA — fix diff `git diff 44f4ac769d cd272fd0b6`, probes on `embed/lap-fix-delta-0cc253` (d27b4bf8da)

No MAJOR. M1 is fixed. One MINOR test gap and two NOTEs.

**Claims**
1. **M1: HELD.** My probe `lap_review_through`, unchanged from `embed/lap-fix-review-0cc253`, on cd272fd0b6: 18,803 runs read as one graph, 0 turn back (0 through span, 0 own span). That is base's count to the run (base 18,803 / 0; old head 18,943 / 161). With M1 restored as a mutant (closed form moved by the chart's span) it goes red again, with `lap_review_rows::a_closed_form_read_through_its_join_reads_a_member_where_params_places_it` and `…::a_run_read_as_one_graph_is_monotone_over_its_parameters`.
2. **`params` an outward enclosure of t + n·(t1−t0): HELD.** By reading: `Pieces::lap = at(t1) − at(t0)`, `Lap::place = t + width·laps`, each step outward; n = 0 gives `t` exactly. By mutant: `place` about a float width to nearest, and `place` about a point width (`at(width.hi())`), both red on `a_members_parameters_enclose_its_place_outward`.
3. **The deck arm's "None at any other width" loses no committed caller's member: HELD, by inspection only.** The one caller that cuts pieces over another span is `present_curved_as` on a through span, and `through_of` refuses a closed edge whose row stops (both its join and lens arms need `!stops`), so a deck row is never cut there. On the own span both sides are the same two floats: the chart's span is `(t0.lo(), t1.hi())` (`plane_curve`, `row_at_interval` in clearance.rs) and so is the pieces' span, so the two width enclosures are identical. Not exercised by any row (m1).
4. **The new rows go red under the report's mutants: HELD.** One build, runtime switches, over `injective::{lap_rows, lap_review_rows, chart_curve_rows, presentation_rows}` with the slow rows included (510 rows, all green unmutated):
   - `Ends::of` as k + n·wind → `a_second_lap_crossing_the_first_is_two_runs`.
   - deck arm ignoring n → `a_kernel_made_projected_row_is_lapped_as_reduced_reads_it`, `a_lattice_turn_on_the_other_axis_moves_the_runs_reach`, `lapped_is_reduceds_reading_on_every_deck_and_lap`.
   - `params` to nearest → `a_members_parameters_enclose_its_place_outward`.
   - (d) `lapped = reduced(place)` → `lap_rows::a_run_across_a_smooth_join_is_decided_rising`, `lap_rows::a_kink_at_the_join_is_not_read_as_one_graph`, `a_second_lap_crossing_the_first_is_two_runs`.
   - M1 restored → the two rows in claim 1.
   - mine, n's sign flipped in `next` → 7 rows, among them the two `presentation_rows` it hit before.
   All as the report's table says.

**MINOR**
- m1. **The deck arm's width guard is pinned by no row. DEMONSTRATED. Class: test gap.** Mutant: the guard removed (`lapped` reads a deck row at any pieces' width). All 510 rows stay green. The guard is the fix's own new refusal and its doc sentence ("Pieces cut over any other width have no deck lap, and read none") is asserted by nothing; no committed caller reaches it (claim 3), so it costs nothing today.

**NOTE**
- n1. `Ends::of`'s sign is caught only by `a_second_lap_crossing_the_first_is_two_runs`, which this pass puts in the slow set (37.5 s). Per PR it runs only when the diff spells it or edits injective.rs; otherwise nightly. The other four mutants each have a fast-set row.
- n2. The deck arm checks the lap's width, not that `lap.t` lies in the row's span; its doc states both as the invariant. Same reach as m1: no caller cuts a deck row's pieces over a shifted span of its own width. `unsure` whether that wants a check or only the sentence.

**Newly broken:** nothing found. `wedge_advances` now reads `p.advance(&((0, i), 0))`, which is `reduced(t)` as before. `at`, `on`, `rate` go through `point_over` / `derivative_over` with the same parts. I did not re-run the whole fast sets or the ring on this head (your hosted runs cover the fast sets), and I did not review the four work rows' rewritten text beyond their headers.

**Executed:** one gate-profile build of cd272fd0b6 + my probe + 8 mutant switches; my probe unmutated; 9 runs of the 510 lap rows (unmutated and 8 mutants). Read: the fix diff's non-test code in full, the fix-pass report, `a_members_parameters_enclose_its_place_outward`, the nextest hunk. About 25 minutes.

CLOSED
