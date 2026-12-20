**VERDICT: APPROVE-WITH-FIXES.** The switch is what the unit decided: no constructor hands out a dual body as finished, the base's own finish runs on the copy, and a dual build stands where its plain build stands on everything I ran. No wrong verdict was found. Two claims the unit lives on do not hold as written, and the rows cannot see either.

## MAJOR
**M1. A dual build still decides the session box on the dual body, at the dual scalar, at two generic doors.** DEMONSTRATED.
- `editor-core/src/eval/framed.rs:447` `Framed::asked_where_it_stands` calls `topo::session_box_at(self.body(), map, tol)`; `topo/src/boolean/combine.rs:389` `graft_placed` calls `finish::moved_and_asked(src.body(), ..)`. At a dual both receive `&Body<Dual>` through the pair's `Deref` and run the box family's checking code on it.
- Trace over the node-for-node row's 39 documents: `session_box_at` ran at a dual 115 times, `asked_after_isometry` 18 times.
- Mutant `skip_box_at_dual` (those two asks answer Ok at a dual): the node-for-node row goes red at 3 nodes. `a-copy-past-the-box`'s placement then builds at the dual, so at head that refusal is the dual-side ask's and no base's.
- This falsifies claim 2 (the session-box verdict is read off the dual body), claim 6 (a move/placement at a dual still asks), the body's "this holds by type", and the closure text of `a-move-at-a-dual-asks-the-session-box-…` ("nothing asked of it"). DL3: "A reading of a verdict … takes the base body". The decision is the same bits, so this is conformance, not a wrong answer. Fix: ask `base()` under `base_isometry`, or file it and reword the closed row and the body.

**M2. The node-for-node row compares no refusal of a dual's own finish gate.** DEMONSTRATED.
- All 5 refused or poisoned nodes are `PastSessionBox` (placement or computing-frame asks) and a poisoning. None is a `NotFinished`. The file's doc says the box is "asked at a dual by the base's own move and finish"; it is asked as in M1.
- Mutant `skip_box` (the base's finish, when called from a dual's, skips the session box): green on the node-for-node row, the finish-count row, `over_base::rows`, the whole topo fast set (5398) and the whole editor-core fast set (3371).
- Also green across both fast sets and the PR's slow rows: `drop_records` (a dual's finish drops its door's contact records), `drop_carried` (the copied graft drops the arrivals' records), `no_flush` (a dual's flush answers empty), and on editor-core `no_census`. `drop_records`, `drop_carried` and `no_flush` are also green on the 66 editor-core slow dual rows.
- So "a copy-out that drops a record" and "a dual gate that skips a check" are red under nothing I could run. "A base finish not run" cannot be written: `T::Finished` has no other maker (by type).
- The unit calls this comparison "the strongest test this design will have, and free only in this window"; the window closes with the request unit. It needs documents that refuse `NotFinished` at `f64`.

## MINOR
1. **"Finding for finding" holds for one defect only.** DEMONSTRATED (pushed rows). A brick with one corner lifted: `f64` and `Interval` name 4 findings (3 `EdgeCertification`, 1 `PlanarFaceResidual`), `Dual64` and `Dual<Interval>` name 1, and not the base's first. The copy stops on its first refusal and the base's gate never runs.
2. **The far brick at a finish, as the row was opened, does not refuse as its base.** DEMONSTRATED (pushed row). A brick carried to x = 2000 as an image, then finished: `f64` `[OutsideSessionBox { walls }]`; `Dual64` `[EdgeCertification { edge 2v1, error: OutsideSessionBox }]`. Same family (`SessionBox`), other finding. The copy's edge door shadows the base's box check, which is part of why `skip_box` is green.
3. **Seven of `CopyOutError::finding`'s eight arms are unpinned.** DEMONSTRATED: mutant `swap_all_but_edge` (every arm but `Edge` returns an unrelated finding) is green on the whole topo fast set. `swap_edge` is red under the checks-3-to-6 row. I found no arm naming a cause its copy did not meet (BY-INSPECTION against `validate.rs` 8786, 8793, 8894, 13417).
4. **The changed census assertion in `r2_m10_di_probes` cannot fail on content.** DEMONSTRATED: `no_census` leaves `the_census_at_dual64_is_the_bases…` green, so the corpus's `f64` census is empty and `d.census == f.census` compares empty lists. Only topo's `dual_finish_is_the_bases_over_its_copy` is red under it.
5. **The reader count understates the Deref surface.** `T::Finished|T::Leaf` in `crates/*/src` is 99 lines in 25 files by my grep (body: 121 in 30). A further 161 lines in 36 files reach the same types by spellings the pattern cannot match (`F: FinishedBody`, `Self::Finished`, `as AtRestPolicy>::Finished`, `impl LeafBody`), e.g. `Boolean::run_pair::<F>`.
6. **Cost at CI's profile is 1.23 (default rayon) and 1.26 (one thread), not 1.17**, whole corpus, best of three: plain 2.93 s, dual 3.61 to 3.72 s. Per document 0.97 to 1.71 (`axis_projection` 1.71, `revolves_on_one_axis` 1.59; body: 0.93 to 1.46). Shares match the table: copy-out 0.27 to 0.28, gate 0.64 to 0.66. Inside Ev's 1.1 to 1.5 in total. The probe's doc comment says `--release`, the body says test profile; nothing guards the number.
7. **Hosted coverage gaps.** `demos (tour + wild)`, `interval` and the python suite were skipped by the change filter; the tour holds the only `stackup` callers outside tests. The slow set ran only the 64 tests the diff adds or edits.

## NOTE
- Claim 1 holds BY-INSPECTION: `OverBase::new` is `pub(crate)` with 8 callers in `props.rs` and 2 in `moved_by`, each over a base finish or leaf; `kept_verdict` is `None`; `Replay`'s constructors are `pub(crate)` and it is `Leaf` only at `Interval` and `Sym`.
- Claim 3: bound and unbound runs stand alike and run the same finishes on every document the record completes (pushed row). `evaluate_unbound` is under `test-support`; `test-features-dev-only.sh` and the dual-doors gate pass.
- Claim 4: cause confirmed by trace: 16 gathers reach the base's gate, 1 carries (`f64`'s `cut_cylinder`), none from a dual.
- A dual's derived `⊔` could in principle refuse where `f64` carries; 0 nodes part, at `Interval` too (pushed row).
- Claim 5: the dispatch's premise is wrong. `f64` does not build the far brick either: the edge door refuses it at all four scalars (pushed row), and this PR does not touch that door.
- Claim 11c READ: a traced step resolves at the nominal `f64` first and the lane pass is guided by that record (`eval/mod.rs` 7204 to 7265). A dual build of a trace-reading document builds a whole nominal `f64` evaluation inside itself: 4 finishes against 2 on the traced boss (pushed row). The corpus has no trace reader, so the finish-count row has an unpinned second exception. 11b not traced.
- A gather at a dual copies its aggregate out twice (`flush_at_rest`, then `finish_assembled`), and each finish completes the copy's rows again. BY-INSPECTION.
- Claim 10: `hollow_island`, `split_operand_gate`, `r2_m10` causes are as stated. The split's `Pieces(Crossing|Overlapping)` refusal is now reached by no verb-level row.
- Tracker: lint ok. Closed and opened rows are right except the move row (M1). Unfiled residue: M1, M2, MINOR 1 and 2, the nested nominal build. The pcert row says "the switch's review" found it; the author did.

## Spec deviations
- Reported: piece-sort copy kept (row filed); refusal worded as the base validator's finding.
- Silent: the session-box ask at a dual's placement and placed graft is not deleted (M1); the comparison is at `Dual64` only and by refusal kind only.

## Rubric
- Idiom/structure 4: the pair delegates to the base's own code and adds no second gate.
- Test quality 2: five gate mutants green across about 8,800 tests.
- Doc/comment honesty 3: "holds by type" and "finding for finding" overclaim; stale text below.

## Style
Exercised Q1, Q3, Q4, Q5, Q6, Q7, Q8 (`over_base.rs` and `copy_out.rs` whole); Q2's pattern over the touched files found nothing.
- `topo/src/copy_out.rs:36-38`: the module doc still says its kernel caller is the role read and "the finish that will gate the copy is the switch's". sure.
- `topo/src/census.rs:8286`: "a dual runs none" (census); it now runs the base's. sure.
- `topo/src/finish.rs:705`: `FinishedBody::MOVE_LOGS_ITS_ASK` still says "at a replay"; no replay is a finished body. sure.
- `topo/src/validate.rs:10085`: "so the dual result gate asks it too"; the unit's own list named this doc. likely.
- `topo/src/over_base.rs:65`: `OverBase::new` takes any two halves at ten sites; the match Ev asked to hold "by construction and only produced there" is held by each caller. I would have one maker take the dual body and the base's finish. likely. Class: the same shape as the Deref row.
- `topo/src/props.rs:10085-10086`: a finished leaf and its body become two `Arc`s at a dual where `f64` shares one. unsure.
- `topo/src/over_base.rs:16-22`: the restated premise is true of a finished pair, not of a leaf pair at an `Interval` base, whose base is tier 2. unsure.
- `editor-core/tests/a_dual_builds_gate…rs`: `standing` cuts a refusal to its first word, so the row's name promises more than it reads. sure.
- `topo/tests/hollow_island.rs:413`: `every_verb_refuses…` now calls no verb. likely.
- A dual's `finish` runs tiers 1 and 2 and row completion on the dual body before any copy, and `moved_dual` can refuse on the dual's own completion after the base's move passed: refusals decided off the dual body that the body's guard list omits. likely.

## Executed
- CI profile, own target dirs. Head: `over_base::rows` 4/4; node-for-node (389 nodes, 0 part) and finish counts (196, 220) reproduced; 66/66 editor-core slow dual rows; topo slow dual rows 40/42, the 2 reds being main's (`work/green/main-red-the-unminted-m7-8-cube-…-in-two-review-cleave-rows`, attributed by that row, not by a base run).
- Ten env-switched mutants in one build, over the whole topo and editor-core fast sets and targeted rows; a trace of box asks and gathers; the cost probe twice.
- Hosted, at step level: CI 50539267642 ran lint, test (kernel) 9036, test (app) 3406, the slow set 64, mesh, tools, corrupt input; closure 50539267599 ran 2176; all green, no red to attribute.
- Not run: sweep's 21 slow dual rows, the tour, clippy on my rows, any merge-base build.

## Rows pushed: `boxfinish/review-replay-switch-B` (5c468a361f)
`topo/src/over_base_review_rows.rs`:
- `a_moved_pairs_dual_body_copies_out_to_its_base`: red under a move that leaves the dual half unmoved (no topo row was).
- `a_duals_finish_names_one_of_the_findings_its_base_names`: red if a dual names a finding its base does not; pins 1 of 4.
- `a_far_body_at_a_duals_finish_refuses_by_its_copys_edge_door`: red if admitted or outside the box's family; pins both findings.
- `a_brick_past_the_session_box_stops_at_the_edge_door_at_every_scalar`.

`editor-core/tests/review_replay_switch_rows.rs` (the first three registered in the slow set):
- `a_dual_builds_refusals_are_its_plain_builds_finding_for_finding`: refusals compared whole.
- `a_dual_over_interval_stands_where_interval_stands`.
- `an_unbound_dual_run_is_the_bound_run_where_the_record_completes`.
- `a_traced_profiles_dual_build_runs_its_nominal_build_inside_itself`: pins 2× finishes.

Holding for a delta read.
