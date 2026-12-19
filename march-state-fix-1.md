# PR 9607 (U15, march state): fix pass 1

Both reviews of the frozen head `fcb77e866` are in; both read APPROVE-WITH-FIXES. Read both reports whole before you start:
- `review/PR-9607/report.md` on `oneround/review-march-state-6242a908` (@ `403784487c`);
- `review/PR-9607/report.md` with `probes.patch` on `oneround/review-march-state-fbbc23f7` (@ `7ea6840e11`).

Their rows and probes are written to be lifted. This is the adjudicated union. Do every item marked TAKE. An item marked DISCLOSE goes into the PR body. An item marked FILE becomes an issue (`python3 scripts/work.py new … --kind issue --program oneround`) with its `file:line` citations.

## Blocking

1. **TAKE: the rustdoc gate.** Fold in your held fix 5c65112c6 for the four links. Then re-point `certify.rs:2788`'s sentence itself: the boundary pass's settling read now goes through `crate::implicit_residual` on the re-posed partner (`boundary.rs` `Partner::settle`), not the deleted `ImplicitForm::residual`. Run the doc gate locally, the workspace rustdoc pass that `lint` step 17 runs, and say in the body that you ran it.
2. **TAKE: `m5_pr7_ssi::a_wall_too_large_for_its_coordinates_refuses_at_its_accounting` is red at ε 1e-12.** At that ε the wall `ε·1e15` is 1e3 m, in the box, and head certifies it, which is the better answer. The row's claim, "far larger than the session box at every ε", is what is wrong. Make the row hold its claim at every ε: size the wall from the session box, past it, not from ε. If the row is meant to measure something at in-box scale, split that into a row of its own with the right expectation. Then run the slow rows of every file you edit at ε 1e-12 and at 1e-6, not only at the default: the nightly runs the slow set at every ε.
3. **TAKE: pin the unit's own numbers.** On these sites, the reviewers' mutants survive every geom-brep row (3,142 fast rows at three ε, and 552 or 3,691 rows with the slow set):
   - **The keep at ε and the arm at Kε.** Lift `a_state_just_past_eps_is_not_kept` and `the_refusals_arm_turns_at_k_eps` (the second report), or `the_keep_and_the_arm_stand_on_eps_and_k_eps_themselves` (the first). One pair of rows is enough if it kills `keep-2eps`, `r-keep-1.5`, `certain-past-5eps` and `r-arm-1.9`. Add the margin row `a_piece_past_the_margin_reads_about_zero_without_panicking`.
   - **Both arms of the slab bisection** (`push_boundary`). The first row: a bisection point whose settle stalls undecided, in (ε, Kε], returns `Err(StepRefinementFailed)` and pushes no state. The second row: a sign-certain stall is read as outside and narrows the bracket. Both must kill `slab-any-outside`, `r-slab-undecided-outside` and `r-slab-certain-refuses`.
   - **The partner in the anchor** (`Anchor::of_net`). Add a row with a partner origin past 1.5× of the wall's nearest coordinate on a re-posed axis (the first report's `plane far-origin x strip` fixture), asserting the partner's origin re-poses exactly. Do not put an exactness assert inside `Anchor::about`: the domain centre and seeds go through it inexactly by design.
   - Report each mutant red, at three ε.

## Behaviour and claims

4. **TAKE: one settle.** `pair.rs` `PairLane::settle_crossing` (l. 660–740) is a self-declared copy of `march::settle`. Route it through `march::settle`. If its system cannot be one, pin its keep-the-lowest with a mutant and a row, and say why it cannot.
   - `section.rs` `settle_by` is a bracketed bisection with its own stops. Do not leave it rendering a `SettleStop` whose doc says "spent its corrections" or "two corrections that did not lower the residual" about a rule that has neither. Either give it its own stop type, or make the rendered text true for it.
5. **DISCLOSE AND CORRECT: the classes in the body.**
   - **The two-round stall.** It ends a Newton that has not begun to converge, and reads it sign-certain. Against base's eight corrections, starts more than 2 cm off the locus on a metre-sized pair that base settled now refuse (first report, MINOR 1: up to 1,599 of 40,000 starts per system). No seed from subdivision or a predictor meets it, and no suite row moved. It is still a class that refuses where base answered, so list it as a fifth class.
   - **Class 1 is wider than stated.** At ε 1.37e-12, an 800 m sphere and a 600 m cylinder against a 1 m strip, both in the box, take the 2 s refusal where base refused at once. Correct the class's extent.
   - **The meter.** `run-tallies.sh` counts the fast set of five crates at three ε. State what it does not see: the slow set, demos, the Python suite, ε 1.37e-12, and the keep and stops, which are `f64` branches and not counted decisions.
   - **The new slab refusal.** A bisection point stalling undecided now fails the whole march where base narrowed and went on. Disclose it as a class, measured by your new row and reached by no suite row.
6. **CORRECT: deviation 5 and the body's R3 sentence.** The R3 quadric lane (`ImplicitPairR3`, `system.rs:129`) is wholly world-read and unchanged by this diff. Only `ImplicitChartR2` and `ParametricPairR4` re-pose.
7. **TAKE: deviation 1's wording against the code.** The endings with no value read (`Fit`, `CrossingUnmatched`, `MarchShortOfFit`) stand on `RefusedArm::Straddle`, whose doc (`recourse.rs` 578–582) says two sound bounds straddle the band. Either stand them on an arm whose meaning is "undecided, no value read", if one exists, or make the text true. If the arm needs a new variant, FILE it instead of building it here, and correct deviation 1's text.
8. **The seven rows and the admitted ε** (second report, MINOR 3). The plane × wall rows hard-code 2e-13 and 4e-13, below PR 9580's floor. At 1.4e-12 and 2e-12 they pass under `world-coordinates`; only the spline-pair doors fail there.
   - **TAKE:** move every seven-row test's ε to admitted values: 1.4e-12 and 2e-12 now, `EPS_MIN` once 9580 lands.
   - **TRY:** look for a plane × wall fixture, in the box, that fails under `world-coordinates` at an admitted ε (farther, larger, or tilted). If one exists, add it. If none does, DISCLOSE that the plane × wall re-posing has no measured hazard at an admitted ε and is kept for uniformity of the doors.
9. **TAKE: tighten the far rows' assertions.** `m5_pr7_ssi.rs:6366` asserts within 1 m and `:6430` within 1e-9 m at ε 2e-13. Hold the carrier's placement within 2ε, as the topo and spline-pair rows do, so the far rows pin the write-back's content and not only its panic.

## Disclose or file

10. **DISCLOSE AND FILE: the off-anchor spellings.** Four spellings of one condition:
    - `CARRIER_OFF_GRID`;
    - `LoopTubeRefusal::OffAnchor`;
    - an off-anchor node refusing as `Pinched { NODE_BOX }`, the same name as a node wider than ε;
    - `Box3::centre_and_reach_on` returning `None`, so a witness is dropped silently.
    The body names only the first two. Disclose the other two. FILE one issue to give the condition one ending, noting that a silently dropped witness is not fail-loud.
11. **DISCLOSE: the node width read after the snap.** `critical.rs` `NodeFrame::on_grid` widens the box before `listed` checks the width. A node within ε by less than ulp(o) now refuses.
12. **DISCLOSE: `SeedRefinementFailed`, a sixth stopped-short ending.** It carries its `Unsettled`, but its ending (`SEED_RECOURSE`) ignores the arm, and `march_seeds` and `closed_loops` `continue` on it whatever its arm.
13. **FILE: deviations 5, 6, 7 and 8,** each with its schedule. The first report notes that deviation 7, a far partner origin falling back to zero, covers the common datum-plane case.
14. **Small fixes:**
    - `march.rs:170` cites `tests/march_state.rs`, which does not exist; point it at the real rows.
    - Set the unit row's `status: dispatched` and drop `blocked_on: [9022]`, since 9022 has merged.
    - A row for `MarchShortOfFit`'s `off_domain` clause, which mutant `short-ignores-offdomain` survives, if it is cheap.
15. **NOT TAKEN, with the reason:**
    - `mutant()` and `MUTANT_SITES` being `pub` in the shipped crate. They are the house pattern, with three other copies; one home for it is not this unit's work.
    - Two types named `Unsettled`.
    - The residual evaluated twice per round.
    - The anchor re-derived per crossing.
    Say in the body that these were raised and left.
16. **Off-target, FILE if not already filed:**
    - the three `pair_section` node rows that take about 40 CPU-minutes each at ε 1e-12 on base and head alike, past the nightly's per-row end;
    - `pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound` going red once at 1e-12. Check for an existing item first. The window-oracle fuzz row is already filed.

## Then

- Local runs:
  - the march's unit rows and the new rows;
  - the slow rows of every edited file at three ε, including 1e-12;
  - geom-brep and topo `--profile ci` at three ε;
  - clippy `--all-targets --all-features`, fmt, run-gates, the doc gate and work lint.
- Then ONE push, PATCH the body with a "Fix pass 1" section, and send me the head. Both reviewers will delta-read it.
- 9607 still merges after 9580. When 9580 lands, merge main and set the seven rows' ε to `EPS_MIN`.
