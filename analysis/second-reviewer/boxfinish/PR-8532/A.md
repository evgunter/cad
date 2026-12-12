REVIEW A — PR 8532 at frozen head a581ae02 (merge base 6de718b296)

VERDICT: NOT-MERGEABLE-AS-IS. One row is red on the head, green on the merge base, and outside what `gate ok` ran; a one-line respelling clears it. Everything else is APPROVE-WITH-FIXES grade: I found no wrong value, tangent, key or refusal.

## MAJOR
M1 · DEMONSTRATED · `crates/geom-core/src/interval.rs`, `Interval::copysign_kink`. `geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` is RED on the head: interval.rs reads 59 endpoints, the pin says 58. The new `negate: sign.0.hi() < 0.0` is a third read where `copysign_deriv` had two. Green on the merge base; green on the head again with the read hoisted (`let negative = sign.0.hi() < 0.0;` used in both places). The row is in the slow set and the diff does not spell it, so the PR gate never ran it; the nightly would name this merge.

## MINOR
m1 · DEMONSTRATED at the function, BY-INSPECTION for a build · `editor-core/src/eval/mod.rs` `SolveScalar::zero_everywhere` for `Dual<T, D>`; readers `mate::turn::aligned` / `across`, and the `identity` shortcut in `mate/value.rs`. This is a SELECTION that reads every tangent slot, so a K-slot build picks another construction than the one-slot build seeded on parameter i whenever another slot's parameter moves a direction that sits on an axis in value. Probe: n = (0 moving in slot 1 only, 1, 0) gives `aligned` None and `across` value (1,0,0) at four slots; the one-slot build seeded on slot 0's parameter gives Some(1) and (0,0,1). So "slot i is the one-slot build, bit for bit, for every operation" does not hold through this site by construction, and which branch p's derivative is computed through depends on what p is chunked with. The corpus never reaches it (below). The body lists the site as a formula site and does not say it decides. The brief's "should the decision ever read a tangent (it did not before)" is wrong for this site: it read the one tangent before. It also sits against README DL5.3 ("a dual takes it on its value alone"), pre-existing. Needs a ruling or a filed item, not a code change here. likely.
m2 · DEMONSTRATED (mutants stay green) · `dual.rs` `Kink::apply`. A settle applied to slot 0 only survives all four of the author's `slots` rows on `First`, `Second` and `Scaled`: no point has a decided kink under a `Trv` deciding value over `Com` tangents. Red only under my `a_trv_deciding_value_caps_every_slot_of_a_decided_kink`.
m3 · DEMONSTRATED (mutant stays green) · `stackup.rs` `Record::read`. Putting back the positional `measured.deriv` passes every existing stackup, m10_4 and msolve14 row: nothing exercises the new `BindingViolation::Options` arm. Red only under my `a_pass_seeded_on_another_parameter_refuses_at_the_binding`.
m4 · DEMONSTRATED (compiles and runs) · `dual.rs` `impl<T: Real> Tangent<T> for T` and `for Slots<T, K>`. `Tangent<Dual64> for Dual64`, `Slots<Dual64, 4>: Tangent<Dual64>` and `Slots<Sym<f64>, 8>: Tangent<Sym<f64>>` all hold, and `Dual<Dual64, Slots<Dual64, 4>>` has `still`, `seeded`, `slot` and + − × ÷. The module docs say "nothing else is a dual" and `Tangent`'s say its impls are the admitted tangents: these pairs have no sentence. Only `Real` is closed (the pin tests that alone). The bound that means it is `T: KinkJacobian`. One-slot arithmetic over any `Real` predates the PR; the `Tangent`/`Slots` breadth is new.
m5 · DEMONSTRATED · `editor-core/src/eval/memo.rs` line 30: "spec D2/D4" became "spec D4/D4". Both parents read D2/D4; the merge commit's `D2`→`D4` alias rename took it.
m6 · BY-INSPECTION · the PR body after the trim contradicts itself: "`SlotCount<K>: Compiled`, which holds for 2, 4 and 8 only" beside "the compiled set is {4, 8}"; "Slots of 0, 1 or an uncompiled count" beside "(now Slots of 0, 1 and 2)". In the tree: `m10_4_seed.rs` asserts at four slots with the message "two slots carry both"; `eval/mod.rs` above the seeding call still says "exactly one binding gains tangent 1.0"; `dual.rs`'s first paragraph still says "with respect to one scalar parameter".
m7 · DEMONSTRATED by my rows passing where none existed · evaluator coverage. The corpus row seeds only each document's FIRST four parameters (documents hold 2 to 165), at f64 and K = 4 only; nothing ran K = 8 or an interval base through the evaluator. `tangent_digest_nodes` at `DualInterval` silently fed no tangent (the fixture impl was left value-only), so a differential there compared values alone.
m8 · BY-INSPECTION · `dual.rs` `sqrt`: `r + r` is inside the per-slot closure, so the module's "value-side factors are computed once" is false there (K interval additions per root at K slots; same bits).

## NOTE
n1 · DEMONSTRATED · two more geom-core reds on the head are main's: `recourse_roster::every_decided_name_is_read_and_every_site_is_listed` and `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these` fail identically on the merge base.
n2 · the trim to {4, 8} was made inside the merge commit (its combined diff against both parents carries it: `SlotCount<2>` removed, pins and rows re-cut), so `git log -p` without `--cc` does not show it. The three stated conflict resolutions read correctly against both parents.
n3 · cost, re-measured at opt-level 1 (the gate's profile, NOT release; one machine, median of 5): corpus Σ one slot 1179 ms, K4 1389 (1.18×), K8 1894 (1.61×); die 1.17/1.73, corner_table 1.13/1.48, plate_param 1.27/1.65. Same order as the body's 1.29/1.74. Reuse counts match the body (die 6/57, corner_table 8/19, kitchen_sink 5/20, pin_in_bore 3/13). The claim is neither guarded nor reasoned at its site: `Compiled`/`SlotCount` say which counts, not why, and `timing` no longer measures K = 2, so the figure that dropped it cannot be re-taken from the tree.
n4 · DUAL-DESIGN DL2 still names `impl<T: ContentBits> ContentBits for Dual<T>`; a re-wording that lands with the change.
n5 · seals admit any `D` (`impl<T, D> Sealed for Dual<T, D>` in geom-brep, locate, projective, profile_lane); harmless, the sealed traits' impls are bounded.
n6 · `verbs/src/mono_anchors.rs` anchors `Dual<f64>` only; the first K-slot caller will code-generate those doors in editor-core.

## Claims
1 one slot unchanged: HOLDS, executed. Dual64, every corpus document, unseeded and on each continuous parameter with the prior threaded: 1,039 runs, 19,656 nodes; value and tangent bits, content keys, reuse counts byte-identical. DualInterval (not in the author's differential): 105 runs, 1,107 nodes, 6 failed and 6 poisoned refusals included, byte-identical.
2 slot i: HOLDS over the corpus, executed; see m1 for the site where it cannot. Every parameter of every document in two chunk compositions: 505 four-slot builds, 1,957 seeded slots, 0 differences. K = 8 on all 35 documents and an interval base at four slots on three: equal. Scalar level: span hull/clip, `scale_pow2`, harmonic composite, empty and NaI tangents stay in their slots.
3 kinks: HOLDS. The `*_kink` signatures take values only, so a decision cannot read a tangent except in `Dual`'s own bodies; a mutant that does so there is red on the f64 kink row. So yes, an f64 kink row can fail.
4 bounds: see m4. No per-count arm in any dual impl.
5 seeding: HOLDS, executed. Five parameters at four slots refuse every node `SlotUnrepresentable { slot: 4, slots: 4 }` and bind at eight; one `seed_env` call site, its refusal returned before any node; nested part runs and the record strip the seeding on purpose. I found no swallowed refusal. The run-time refusal follows the existing `TangentUnrepresentable` posture; accepted.
6 readers: one production reader (`stackup`), now by parameter (m3). Swept `.deriv`, `deriv:`, `Dual {`, `TangentSlot(`, `.slot(`, tangent combinators over every root. Cannot match: a reader through a generic `T: Real`, or one built inside a closure handed to `Tangent::each`.
7 memo: HOLDS. "Key feeds slot 0 only", alone: the author's row red (its second clause) and mine red. Priors under rotated, shortened and empty seedings at 4 and 8 slots read as fresh, with 0 < reused < nodes. Another count as prior is a type error (doctest passes).
8 names and tags: complete (`slot_unrepresentable` in both homes; census row `seeding`).
10 mutants on the author's rows: zip reads other slot 0, map reads slot 0, `Second` and `Hull` on slot 0 only, `Every` on slot 0 only, unit = splat, seed in the wrong slot: all red. Survivors: m2, m3. `each` short-circuit: red only on my `plain_constant` row at scalar level, and on the memo rows.
11 gate: run 49025270347 is on a581ae02, attempt 1, every job that ran green at step level (python suite, doc-tests, both eps steps, slow-set job ran both `dual_slots` rows: 36 s and 102 s). Skipped by the filter: demos, interval, step export. Locally: clippy `-D warnings --all-targets` clean in demos/tour, demos/wild, benches; geom-core full suite 1425/1428 (M1, n1); `dual` doctests 7/7; editor-core's 47 census/roster rows green.

## Spec deviations
Reported: K = 2 dropped (unit owes K = 1, 2, 4 timing; the K = 2 figure is in the body only). Silent: m1; M1.

## Rubric
Idiom/structure 4: one formula per site over `map`/`zip`, kinks decided once by a value-only signature; `Kink` carries arms f64 can never make.
Test quality 3: the on-kink scalar rows are strong and kill most mutants, but two classes of mutant survive and the evaluator rows cover four parameters at one count and one base.
Doc/comment honesty 3: D4/D4, a stale first paragraph, a body that contradicts itself after the trim.

## Style (exercised Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8; `dual.rs` read whole)
- Q1 `analysis.rs` `SeedScalar::SLOTS` beside `Tangent::SLOTS`, and `SeedScalar::seed` beside `Dual::seeded`: two spellings of one count and one act, with `seed`'s `None` split into two refusals by the const. likely.
- Q1 `dual.rs` `Dual::constant`/`variable` beside `still`/`seeded(_, TangentSlot(0))`. sure.
- Q1 the fixture's two `ValueChannelBits` impls for a dual had drifted (m7); `dual_slots.rs` re-runs the unseeded one-slot build once per empty slot. sure.
- Q7 `analysis.rs` `Seeding(Vec<(TangentSlot, VarId)>)` stores a slot that always equals its index. likely.
- Q7 `dual.rs` `Kink`: `Hull` exists at f64 only to be answered by `tangent_hull` returning NaN, and `copysign` passes `self.deriv` twice because `Scaled` reads one side. A decision type with arms a scalar cannot produce. likely.
- Q2/Q5 `eval/mod.rs` `seed_env` is guarded by `is_empty` at its caller and again inside; `PriorRefusal`'s "the box and the seed are in every slot's value" now uses "slot" for a second thing. unsure.
- Q3 `dual_slots.rs` memo row never asserts that a cross-seeding run reused anything; it is red under the mutant today, but a corpus change could empty it. likely.
- Q6 see n3: a measured choice with its reason in a PR body. sure.
- Q8 `dual.rs` header is now 203 lines with eight doctests, still opening with the M0 history; the file is 3,080 lines. unsure.
- Class note for m2/m3: a new arm with no row that fails when it is removed. I would also look at `store.rs`'s per-slot dt/dp (no K-slot row; I did not write one) and `PlaneUnitTarget`.

## Not done
No release-profile timing. No geom-brep or topo slow-set run (their test binaries were not built here). No document-level witness for m1.

## Rows pushed: `<A's review branch>` (gates, fmt, clippy clean; all green on the head)
geom-core `dual::tests::slots`: `a_trv_deciding_value_caps_every_slot_of_a_decided_kink` (red: settle on slot 0 only, First/Second/Scaled/Hull); `the_span_door_and_the_harmonic_composite_agree_slot_for_slot` (red: zip or map reading slot 0); `an_empty_or_nai_tangent_stays_in_its_own_slot_at_interval` (red: hull or `Every` on slot 0 only); `a_dual_moving_in_any_one_slot_is_no_plain_constant` (red: `each` short-circuit).
editor-core `dual_slots_counts` (four in the slow set): `slot_i_of_an_eight_slot_build_is_its_one_slot_build_past_the_fourth_slot`, `slot_i_of_a_four_slot_interval_build_is_its_one_slot_interval_build` (both red: seed in the wrong slot); `a_prior_under_another_seeding_order_or_length_serves_only_like_slots` (red: key feeds slot 0 only); `five_parameters_refuse_at_four_slots_and_bind_at_eight`; `a_seeding_reads_each_parameter_from_its_own_slot_and_no_other`; `a_normal_moving_in_any_one_slot_is_not_aligned` (pins m1's every-slot read).
editor-core `stackup::tests::a_pass_seeded_on_another_parameter_refuses_at_the_binding` (red: positional read). Fixture: the interval dual feeds its slot.

Holding for the delta read.
