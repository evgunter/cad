retry-rows: the follow-ups to M2. (M2 itself, the per-rung table, went in my previous message.) Measuring only; the probe branch is still a55fcceacc, and every probe and knockout below was local and is reverted.

(a) THE PAD AT SYM11 (3.152e3·ε, whole box, the row's own replay). Plain-walk freezes 59 → 63:
- Gone: 3 Add and 3 Sub coefficient freezes over a 36-term, degree-36 numerator on a 6-term denominator.
- New, +10: three Powi ^2 on the coefficient bound (kids of 18 terms at degree 27, and 8 terms at degree 15); three Powi ^2 on the degree bound (a 30-term kid at degree 85); one degree-108 Add.
- Outcomes: every predicate tally is unchanged except 8 segment_direction_axis Definite readings, no longer asked (the mint's axis questions). A definite reading walks no form, so those 8 do not cause the freezes. The new freezes are larger forms built from the recorded radial (squares of distances whose kids carry it), inside decisions whose answers do not change: symbolic 1563 on both trees.
- I could not attribute them to a predicate. The shape-to-record pairing is unreliable on main (1430 asked against 1402 records on the bracket's root leaf), and the shape report renders explanations only for decisions left numeric.

(b) M1 WITH THE FOUR CARRIER-END ENTRIES DELETED (env knockout of all four), the sym11 row: identical to M1 without the deletion. bracket 1385/1585/22, pad 1563/1792/63, plate 975/8, annulus 535/8, link 857/670. The row is red on the pad's ceiling (63 > 59) either way. So in the state that would ship, the ceiling reads 63.

3. FOR THE UNIT'S BRIEF.
Green under M1, red on main:
- a_nodes_result_at_the_symbolic_scalar_is_its_keys::one_key_one_result_across_leaves_in_a_drive_that_retries (bracket version, "retried 72")
- a_nodes_result_at_the_symbolic_scalar_is_its_keys::two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without
Pins that move, each green on main and red under M1 unless noted. I ran editor-core whole and profile and sweep whole on M1, then M1's profile/sweep failures on main:
- decide_3_split_rows_interval::decide_3_no_predicate_loses_a_decision: r2_filleted_bracket/carrier_matches_mapped_source ([315,18],[315,18]) → ([327,6],[323,10]). Those are the values the row's own comment records from before the radius was stored as decided, so rule G's trade is back for the ladder to take. The row's next pin, carrier_on_surface_1 [235,8], is masked by the first assertion; I did not read it.
- m10_9_pins_interval::m10_9_what_the_registry_buys: the bracket's door discharges, pinned stop "Some(58) … measured 50" → Some(64). Door open 1379 / numeric 1580 against shut 1315 / 1644, frozen 21.
- sym11_exact_channel_rows::sym11_the_exact_channel_never_contradicts_past_the_ceiling: pad frozen ceiling 59 → 63 (red). Bracket 1356/376 → 1385/22, which passes; its pin (1324/376) could tighten.
- sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt: already red on main (pin 1436, main reads 1492/1867/18/70). M1 reads 1513/1841/18/73.
- profile recorded_directions::each_verb_records_what_it_holds_on_the_loop: the rounded square's fillet corners None → Some(Arc{start, end}). One recorded radial reads (1, −6.1e-17) rather than an exact axis, since the leg directions come through the sin/cos round trip. The unit should decide whether a decided axis leg should record the exact axis.
- Not read: sweep reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed ran over 34 minutes on M1 and I stopped it; not run on main.
- Everything else red under M1 (editor-core 18, profile 1, sweep 30) is red on main too and unchanged in status.
The retry rows' fixture: I recommend the unit move it back to the bracket.
- With M1 the bracket retries 72 over its drive, through the rule-G mask past a freeze (each such decision has 3 to 5 frozen nodes with the ladder off), not through an axiom.
- The bracket rows cost about 9 s and 21 s, against the pad's 64 s and 93 s.
- The pad's rule-A retries stay pinned by sym_9.
If #8382 has merged by then, that is a re-cut of the two rows' fixture back, with the premise guard kept.

THE DRIVE-MEMO ROW (m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials, the race configuration, 8 terms, degree 3). Measured at 56610d06aa^1 = d140bf195a (green) and 56610d06aa (red).
- Before: frozen 204. All are plain-walk freezes on the DEGREE bound: 192 Mul nodes with one factor the zero form (0 over a degree-3 denominator) or a constant over a degree-3 denominator, and 12 Powi ^2 of 0 or 1 over a degree-2 denominator.
- After: 0. Every predicate tally is identical on both sides (symbolic 7584, numeric 9060, receipt 1 certified / 7 refused); the memo holds 60 fewer forms and 4 fewer atoms.
- So a drive that freezes nothing is the right outcome of the mint. The frozen nodes were products of zero and of the frame's normalising constant, and they decided nothing. With circle frames minted decided, those forms are never built.
- What the row should pin: its subject is agreement of the per-leaf NEED column across schedules and dials, which means nothing unless the drive freezes and its leaves need different amounts. On today's main the slab at degree 2 (8 or 4 terms) does that: frozen 192, need [96,96,96,48,48,48,48,48] (2 distinct), 1 certified, the same receipt. At degree 3 with 4 terms it still freezes 0. The plate (8/2: 76 per leaf; 8/3: 18 per leaf), link and bracket freeze, but every leaf needs the same amount.
- I have not looked at what the slab's degree-2 freezes are; the dial is the row's own.

Trees: main checkout clean on the probe branch. The 39e0 and 4dd7 builds are kept. Two more worktrees, at d140bf195a and 56610d06aa, are built and clean. Nothing is running. Stopped; waiting for the unit's brief.
