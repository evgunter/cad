# PR 9030 (chart-turns): fix list 1, from the review

The review (`oneround/review-chart-turns-37685333` @ 554ef9779a, `review/PR-9030/report.md`) is APPROVE-WITH-FIXES, with no MAJOR.
- C1 stands, with a proof: `fl` is monotone and the stored TURN is below 2π, so no true whole turn reads short.
- 126 bodies have identical verdicts, base against head.
- The hosted run is green, the cone graze row included.
Read the report whole, then do the following in ONE push (interim commits to `oneround/chart-turns-wip`).

1. **M2 first: `on_sphere` reads stored latitude circles off the sphere.** At the unit level the head newly says "not on the sphere" for 51 of the reviewer's 1,194 stored latitude circles that base read as on it. A latitude circle on a sphere is geometry people write naturally, so this must not refuse a body.
   - **Trace first:** what does `on_sphere`'s reader do when it answers no? Does it take another path that still decides, or refuse? Use the reviewer's probe circles placed on real faces, at ε 1e-9 and 1e-12.
   - **The fix:** `on_sphere` asks whether a stored circle lies on a stored sphere. Stored numbers are rounded, so a circle written on a sphere generally lies off it by a few ulps. The answer has to be read at the band, as every other "lies on" in the kernel is: the distance form classified against the run's band, Zero meaning on. It must not be an `Interval` enclosure that must contain exact zero. Make it so, unless the reader's consumer needs an exact claim; if it does, STOP and send me why.
   - **Report:** the unit counts (the 1,194) and the body counts, base against head. State the change in the PR body either way.
2. **M1: `under_a_turn`/`span_width` (`injective.rs` about 9849)** still reads the turn as `fl(hi − lo) < TURN`. That is this PR's own class in a sibling reader the token sweep could not match. For a closed whole-turn edge it reads "under a turn" at 13.7% of starts. Re-pose it on stored ends, as `whole_turn` now is, and report the decisions that differ and any verdict that moves. Add a row that goes red on the old form.
3. **M4: lift the reviewer's row** `an_extent_an_ulp_short_of_a_turn_is_known_not_wrapping` (code in the report). Check that both of the reviewer's ±1-ulp mutants go red on it.
4. **M5: three checks with no row that can go red.**
   - `posed_extent`'s within-row meet: 33 posed rows pass with it off.
   - `iso_bounded_domain`'s `closes_in_chart` guard: 86 clearance rows pass with it off.
   - `continues`' far-key disjunct: 58 rows pass with it forced.
   For each, add a row that goes red when it is removed or forced. If you can show it cannot be reached, delete it and say why.
5. **M3: make the filed design row neutral.** It will be handed to designers as a problem, so it holds only facts the tree shows. Strip the candidate answers: "overhang read as its start … or the window cut at its turn" and "reads a corner's end as the meet alone". Keep the measurements and the classes that refused.
6. Merge `origin/main` and re-derive any gate counts it touches. The row's state-sync is the last commit.

Then report the head and the hosted run (each red attributed: the PR's, or main's with its row). A delta read follows: items 1 and 2 change code.
