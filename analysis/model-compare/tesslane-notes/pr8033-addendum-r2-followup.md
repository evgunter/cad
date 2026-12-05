REVIEWER — ADDENDUM, FOLLOW-UP to my two-part report (your notes of 13:54 and 14:09 reached me only after it was sent).

**G1 is cured at 06c254b763; with that my verdict on the addendum is APPROVE-WITH-FIXES** (G2 and G3 stand; G4 is answered by the run below).
- The one line, read: `git diff --stat 70bacbec5e 06c254b763` is `.config/nextest.toml`, 1 insertion, 1 deletion. The script's own parser on that tree's overrides: override 0 parses to 7 entries, exactly the seven `spline_section_trims` rows, group `section-trims`; override 1 (main's) 15 entries.
- Hosted run 47525812360 on 06c254b763, read at the step level:
  - `viewer app feature`: success (the step that was red on 70bacbec5e is green).
  - `test (app)` (145692390583): success. `check-slow-set-names`: "7 of 7 ci override 0 entries checked". Fast set 5,297 passed at each of three passes; the slow-set step 35 of 35 in 926 s, the seven section-trim rows 104 to 258 s each, all PASS, at the default ε.
  - `test (kernel)` (145692390546): failure, one failed step (13, the ε 1e-6/1e-12 step), one FAIL: `sweep::all self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds` at ε 1e-12, not a file of this unit's. I did not check that row on main myself. Its name check printed "0 of 7 ci override 0 entries checked" (mesh is not in that job's listing), which is the script's ordinary unchecked case, not a red.
  - lint, demos, sym, mesh budget meter, tools, python, corrupt input, step export, interval: success. `gate ok`: failure, following the kernel job.
- Nothing else of 06c254b763 was read; everything else in my report is of 70bacbec5e.

**Claim 7 on the corrected premise (only the nightly runs a slow row at 1e-12).** I confirm the premise from the app job's log: its ε step runs `--profile ci` with the default filter (two 5,297-test passes of about a minute), and the slow-set step has no `CAD_TOLERANCE_EPS`.
With the nightly alone at stake I would still run the three, not the seven, and for the nightly's reason only:
- What the four rows would add there is about 3,900 s of test time (849 + 1,482 + the other two, by the row's own messages and the config's table) inside a group of two, on shards you report at 53, 95 and over 120 minutes with the last already cancelled at its cap. A shard that hits its cap loses the report of every test it had not started, so adding these rows trades four rows' 1e-12 reading for an unknown number of other crates' rows going unreported. That is a bad trade until the 1e-12 row has a fourth shard or the cap moves.
- What the four rows read at 1e-12 is almost entirely the booleans and the rows' own mass-property checks; the part this unit owns (the chord pass on an already-built body) took under a second on the two bodies I timed there. The three kept rows already exercise that part at 1e-12 on a pole-axis loop, a wall pose and a cone.
- Two conditions I would attach. First, G3: at 1e-12 the four rows report PASS in about 10 ms and their SKIPPED line is discarded by the `ci` profile, so the nightly's 1e-12 legs will list them as passed; if they are not to run there, the honest spelling is one the report can show (the filter of the 1e-12 legs excluding them by name, or a floor the coverage job reads), since `stood_down`'s own doc says it is not that. Second, the choice of three leaves the near-pole schedule unread at 1e-12 (both rods stand down); swapping the ball outside the wall (a plain pose, 469 s there by the config's table) for the thin rod round the pole (625 s) would cost about 160 s and read it.
- If a fourth shard is cheap, the cleaner answer is all seven and no stand-down code at all; I have no way to price that from here.

Nothing was committed, pushed or posted; the checkout is still at the bare 70bacbec5e.
