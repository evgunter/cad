# PR 9591 (conic-distance walk): fix pass 3, the last one

Both last delta reads on `431f54d571`: **APPROVE-WITH-FIXES, no MAJOR**. The reports:
- `oneround/review-conic-distance-walk-dbed6ff0` @ `d8a4863a2d`, `review/PR-9591/delta-report-2.md`;
- `oneround/review-conic-distance-walk-d8a01b0d` @ `fffd615db8`, same path.

Read both. This pass is disclosure, rows and docs; no reading changes unless an item says so. Discipline as before (`docs/prompts/implementer-discipline.md`). The foreground rule: setsid-detach anything past 600 s and poll it.

1. **The line door refuses through the pose (a class; one report's E1, its Appendix A).** `pose.rs` reads every arm three-valued, so a line near-tangent to a cylinder (slope 1e-3 to 3e-2 off the axis) with a span end within ε of the wall now refuses `Pose(Meter{Kappa, curve_face_end_run_budget})`, where main answered: 1,226 of 5,760 spans (r 0.01/1/100, ε 1e-9/1e-8). Main's answers there were short of the end rule (978 Inside with no end meeting, 248 joined at one end), so they move from unsound answers to refusals, which this unit is allowed to do.
   **Ruling:** accept, disclose and pin; do not change the reading here. But it is geometry a user writes (a drafted edge trimmed mm from its tangency), so it does not stand as a refusal for good.
   - The body and the comment at `cross.rs` l.1481 stop saying every other door reads as before; name the class with the counts.
   - Add a default-set row in which a span main answered now refuses typed.
   - File an issue (`work.py new … --kind issue --program oneround`, P1): the line door should decide these ends (find the end meeting) rather than refuse. Cite the reviewer's probe.
   The other report reads the non-conic doors as two-valued. If you find E1's probe does not reproduce, stop and tell me.
2. **E2:** D2's regression ("a gap end reads Off") is pinned only in the slow set. Add a default-set row that the mutant turns red.
3. **E3:** D4 stays disclosed. `conic_distance`'s module doc states that it assumes the session box, which topo checks.
4. **The judge (the other report's MINOR 1):** `conic_oracle::settled_meetings` cannot see an end owed a meeting when the root is off the arc. Narrow the sentence "every arc answered holds the settled standard" to what the judge checks, and add that case to the filed oracle row (or extend the judge if that is under an hour).
5. **Counts in the body:** outside the box, 2 wrong and 32 short of the standard where main refused (ε 1e-12, radius 1,486 m to 1.5e6 m), unchanged as ruled; and the a=9000 m pose's 7. D3 costs 42 of main's meetings per end on the probe (23 of 60 on your row).
6. **NOTES taken:**
   - `RunReading::Off`'s doc says it is also returned for an end in the gap, read as main reads it (ruling (b)).
   - Remove the redundant re-sort in `place_past` and the all-joined reading in `place_by_runs` only if a mutant shows them redundant and a row stays red. Otherwise leave them and say why.
   - Style: drop the "as main read it" comments and row names that name main (say what is read); source the 6.2e6 ε figure or drop it; make the unreachable `unwrap_or_else` default an `expect` with its reason.
7. **The hosted tour-walk red is main's.** One line in the body naming `work/oneround/the-tours-loop-to-bulb-union-refuses-since-the-loop-stops-landed.md`.

Then: run the new rows at the three ε, the mutants for items 1 and 2, the workspace at ci, the gates, clippy, fmt and `work.py lint`. Push once and send me the sha. I read this pass myself; no further review.
