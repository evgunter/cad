VERDICT: APPROVE-WITH-FIXES. The switch is what the unit decided: no path hands out a dual body as finished, and the base's gate does gate a dual's finish. No MAJOR. The fixes are one silent spec deviation (a session-box ask still made on the dual body), three sentences in the PR body and docs that the tree does not hold, and test gaps that mutants walk through.

## MINOR

M1. A placement at a dual still asks the session box of the DUAL body, through Deref. DEMONSTRATED. sure.
- `editor-core/src/eval/framed.rs:447` `asked_where_it_stands` calls `topo::session_box_at(self.body(), map, tol)`; `topo/src/boolean/combine.rs:389` `graft_placed` calls `finish::moved_and_asked(src.body(), ..)`. Both are generic and at a dual read `&Body<Dual>` off the pair.
- Mutant `skip_box` (every session-box ask made under the base's finish, leaf, take or move at a dual answers Ok): in the node-for-node row `a-copy-past-the-box` and `copies-apart-assembled` STILL refuse `PastSessionBox` at Dual64; only `copies-apart-united` and `-subtracted` part. So two of the four refusing documents are refused by a verdict decided at the dual scalar on the dual body.
- Consequences: (a) claim 2's guard list is incomplete, and this guard is by convention; (b) the unit's "Deleted here: the session-box ask in a dual's move" holds for `moved_by` only, a silent deviation; (c) the riding row is closed with this instance of it open and no row filed; (d) the test file's module doc, "asked at a dual by the base's own move and finish", is false for two of its four documents. It decides on the value channel, so I found no wrong verdict.

M2. "A dual's finish refuses in its base's words, finding for finding" is false where the copy refuses. DEMONSTRATED. sure.
- Probe: a brick with one corner point lifted 0.25. f64 and Interval: 4 findings (`EdgeCertification` on edges 1, 4, 5 and `PlanarFaceResidual`). Dual64 and Dual<Interval>: 1 (`EdgeCertification` on edge 4, the first curve slot the copy reaches).
- The one finding is byte-equal to the base's finding for that edge, at both bases, so the mapping names no cause the copy did not meet on this arm. The other arms (`Row`, `RowCarrier`, `RowOnPendingFace`, `Approx`, `ApproxUnfitted`, `OrphanCurve`, `Band`) I only read: each maps to the variant `validate.rs` raises for that record (8894, 9731, 8786, 8793).
- `NotFinished`'s doc ("every finding the gate made, none folded") does not hold at a dual on a refused copy; nothing says so at `CopyOutError::finding` or `over_base::copied`.

M3. Test gaps, by mutant (one instrumented build of the head; switches off is the head). DEMONSTRATED. sure.
- `drop_contacts` (the dual's finish hands the base no records): green on `over_base::rows`, the policy rows, the copy rows, the node-for-node and finish-count rows, the census row and 86 editor-core dual, stack-up, glue and contact rows. Red only under my row.
- `drop_carried` (a `⊔` graft's carried records dropped in `copied_assembled`): green on all of the above. No row holds it; I did not write one.
- `drop_rows` (the copy stores no chart row): green everywhere. The base's completion derives them again, so no row shows a dual's stored row image being gated.
- `skip_join`, `skip_volume` (the base gate skips check 11 or 7 at a dual): red in `over_base::rows`, GREEN in the node-for-node row. That row compares 389 nodes of which 5 refuse or poison at f64, all on the session box, so it can fail only on the box, and for two documents not on the base's ask (M1). It also compares only the refusal kind's variant name, not findings.
- `nomove_dual` (the pair's move leaves the dual body unmoved): red in node-for-node (15 nodes) and finish counts; no topo row saw it before mine.
- `drop_joints`: red in `a_dual_corpus_copies_out_to_its_plain_build`. `drop_nullfaces`: red in `copy_out::tests`.
- "A base finish not run" cannot be built as a mutant: `AtRestBody` has no constructor but its gate and its move, and `OverBase::new` is `pub(crate)` with eight callers, all in the `Dual` impl. By type.

M4. Dangling prose the PR's sweep (`Replay`]'s "A tier-3|crate::Replay`) could not match. BY-INSPECTION. sure.
- `editor-core/src/product.rs:47-50` ("At a dual the finish is tier 2 alone, a replay carrying no verdict").
- `editor-core/src/stackup.rs:17-20` ("its gates are structurally absent at a dual").
- `topo/src/finish.rs:557-560` (`CensusedLeaf::Finished`: "(f64, Probe, a dual) ... one allocation"; at a dual they are two pairs).
- `topo/src/finish.rs:1299` ("a dual, whose taker finishes nothing").
- `topo/src/census.rs:8286` ("which no census reaches: a dual runs none") and `:8574` ("at a dual, tier 2 alone").
- `topo/src/props.rs:9703` ("the dual's replay").
- `topo/src/copy_out.rs:37-39` ("Its caller in the kernel is a dual's role read; the finish that will gate the copy is the switch's").
- `topo/src/pieces.rs:143` ("which at a dual carries no verdict"). likely.

M5. Owed by the unit and neither done nor filed. BY-INSPECTION. sure.
- Cost on the tour: the unit says "measures both cases on the corpus and the tour". The body says "The tour was not measured"; it is not among the deviations and has no row.
- Claims 11b and 11c: the PR traced and filed only the end-parameter one. The other two are not mentioned in the body or the tracker.
- "The list of test fixtures that now refuse (53 files call doors at a dual directly)": three are listed, from the binaries the author ran.

M6. PR-body numbers and premises I could not reproduce. DEMONSTRATED.
- "121 lines in 30 files": the body's pattern over `crates/*/src` gives 113 lines in 25 files; `::Finished\b|::Leaf\b` gives 260 lines in 41 files (`<T as AtRestPolicy>::Finished`, `F::Finished`, `Self::Finished` are missed), and 33 src files name the two traits. sure.
- "The far brick no longer builds at a dual: the dual's own edge door now refuses": the same brick is refused at the f64 and Interval doors too (`DescriptionUncertified{OutsideSessionBox}` at the mint, all four scalars). So it is no regression against f64, and the dispatch's "f64, which builds it" is wrong at this head. The move is the right reproduction: it is the only way any scalar reaches a far brick. sure.

## NOTE
- N1 (claim 4). Cause confirmed by measurement: with the arrivals' verdicts never kept, `cut_cylinder` runs 4 finishes at f64 (total 197), equal to Dual64's 4. sure.
- N2 (claim 9). Re-taken over all 35 documents at opt-level 1, one rayon thread: dual 1.19 plain builds (author 1.17), copy-out 0.30 (0.27), base gate 0.68 (0.64), 277 bodies; per document 0.98 to 1.36. Taken on the instrumented build with a compile running beside it, so read the ratios, not the ms. The probe's doc comment says `--release`; the body's command does not.
- N3 (claim 3). `evaluate_unbound` is `evaluate_recorded`'s descent with no binding: it runs every node a bound run runs, plus the nodes the record refused. Read, not executed. It is reachable only under `test-support`; `test-features-dev-only` and `dual-doors-only-through-the-record` both pass at the head.
- N4 (claim 11c, read by a helper, not executed). At a dual the profile arm runs the trace twice: at f64 over the nominal (`eval/mod.rs:7205`), then at the dual guided by its record (`:7268`), and never reaches the second after the first refuses. The claim holds where the dual's value channel is the nominal's; over a point box off the nominal the dual pass traces inputs the in-node f64 pass did not. likely.
- N5 (claim 11b, read by a helper). The section-pair certifier's refusals are consumed in `boolean/ops.rs` alike at every scalar; one consumer, the sphere extent scan (`ops.rs:~7753`), goes on past a refused verdict on its own closed-form read. Not this PR's. unsure.
- N6. `Replay` is a box leaf by convention of its bounds: `LeafBody for Replay<T>` needs `Leaf = Self`, and `Replay::of` is `pub(crate)`; `Replay<Dual64>` still names a type that nothing constructs.
- N7 (claim 5, checks 3 to 6). The row is red under nothing I ran, but it reads right: the base door refuses, the dual door mints, both finishes refuse `EdgeCertification`. Nothing is left of that row.

## Spec deviations
- Reported: the role read's copy per read (row filed); the copy's refusal spelled as the base's finding.
- Silent: the session-box ask on the dual body at a placement and a placed graft (M1); the tour's cost (M5); the two untraced claims (M5).

## Rubric
- Idiom and structure 4: the pair is small and its only constructors are the `Dual` impl's; `Deref` to the unchecked body is the standing hazard, ruled and filed.
- Test quality 3: `over_base::rows` kills each skipped check; the node-for-node row is narrower than its name, and two dropped-record mutants live.
- Doc and comment honesty 3: the touched docs are right; nine stale passages remain and three body sentences do not hold.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (`over_base.rs` and `copy_out.rs` read whole).
- Q1. `over_base.rs:179-238`: `FinishedBody` and `LeafBody` for the pair repeat `into_body`, `records` and `moved_by` line for line, beside an inherent `into_body`. sure.
- Q1. `props.rs:10019-10125`: eight spellings of `Arc::new(OverBase::new(Arc::clone(dual), base))`, and `finish_completed` and `leaf_completed` differ in one call. likely.
- Q1. A dual now has two copy-outs of one operand in play, the finish's and `roles_at_base`'s per read; the PR names it and files it. sure.
- Q2/Q5. `over_base.rs:9-11` promises "every verdict ... a reader takes is the base's"; M1 is a verdict that is not. sure.
- Q2. `over_base.rs:17-23`, the restated tier-3 premise: true of a pair its finish made, and after a move only because two separate calls took one isometry (my row pins it); nothing in the type ties the two halves. likely.
- Q3. `a_dual_builds_gate...rs:147` `refused >= 4` holds on 5 refused nodes; the row would pass with every corpus node standing alike for any reason. sure.
- Q3. `over_base.rs:386-391`: `any(OutsideSessionBox)` after an equality with the base adds nothing the equality lacks. unsure.
- Q4. The stale passages of M4 are the doc-rotted kind, not code drift. sure.
- Q6. `DERIVED_AT_A_GATHER` is a pinned exception with a row; the 1.17 figure rests on an ignored probe with no guard and no reason at the claim site. sure.
- Q7. `standing()` (`...rs:85-95`) takes a refusal's kind by cutting its `Debug` text at the first space, paren or brace. likely.
- Q7. `OverBase<S, B>` leaves `B` free: any `B` forms the type, and only the trait impls bound it. unsure.
- Q7. `CopyOutError::finding` scans every face per call to name a surface's face; fine at one finding per refusal. unsure.
- Q8. `copy_out.rs`: `stored_differences` compares records by `Debug` text for nine arenas; a pre-existing shape. unsure.

## Executed
- Clean head, CI's profile (opt-level 1, `RUST_MIN_STACK=8388608`): topo `over_base`, `hollow_island`, `split_operand_gate`, `at_rest_policy_tests`, `copy_out`: 35/35.
- Clean head: every topo integration file that names a dual, slow rows included: 136 pass, 2 fail, both `review_cleave_nurbs_lane` f64 fixture rows already filed as main reds (`work/green/main-red-the-unminted-m7-8-cube-...`). topo lib rows matching `dual`: 49/49.
- Instrumented head, switches off: node-for-node (389 nodes, 5 refused, 0 parted) and finish counts (196 and 220) reproduce; 86 editor-core dual, stack-up, glue and contact rows pass.
- Ten mutants over those rows (M3, N1); the cost probe (N2); two probes (M2, M6).
- Clean head, `demos/tour` at `ci-tour`: `tolerance`, `chaintol`, `plate`, `mcplate` rows 5/5, the plate verdicts' pinned bits among them. The hosted run skipped the tour.
- Hosted, step level (claim 13): CI 50539267642, closure 50539267599 and merge ref 50539266221 are green with no red step. Ran: change filter, corrupt input, lint with gates, test (app), test (kernel), mesh budget, tools, and the slow set over the tests the diff adds or edits only. Skipped: demos (tour + wild), the tour's eps walk, the python suite, interval, sym instrument, step export, viewer wasm, the cache primes. So the unedited slow set and the tour ran nowhere but in the slices above.
- Not executed: profile, pncad, mesh and step-import binaries locally (hosted test and closure jobs are green on their fast sets); the merge base (no red to attribute but the two known ones).

## Rows pushed
`boxfinish/review-replay-switch-A`, commit c79d5178b4, `crates/topo/src/over_base_review_rows.rs`; 3/3 pass on that branch.
- `a_moved_pairs_dual_body_copies_out_to_its_bases_moved_body`: red under the pair's move leaving the dual body unmoved.
- `a_duals_finish_keeps_the_records_it_was_handed`: red under the dual's finish handing the base no records.
- `a_refused_copys_finding_is_among_its_bases`: red under a copy arm mapped to a finding the base does not make; its doc states the 4-against-1 of M2.

Holding for a delta read.
