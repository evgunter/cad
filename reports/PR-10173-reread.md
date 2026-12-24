# The re-read of PR 10173, as reported

Re-read of PR 10173 at `b38356bff796b2c55364f8bc2c3d1efe278afbcb`

## Verdict

**APPROVE.** The unit as it stands does what its eight claims say. No MAJOR, no MINOR on correctness. Two rows gaps (one closed by a row of mine), and notes. My earlier MINOR (two readings per claim) is gone: the two rows I left ignored are un-ignored unchanged in what they ask, and green.

Rows: `scalar/review-allowed-side-2` @ `e5539b17df` (two commits, no trailers): new `crates/geom-core/tests/a_two_sided_reading_is_the_bands_alone.rs` (5 rows, one probe-gated), its `mod` line in `tests/all.rs`, and one row appended to `crates/editor-core/tests/m10_5_clearance_interval.rs`.

## Findings

1. **NOTE, DEMONSTRATED. A claim at a point of the symbolic scalar had no row.** With the claim bit dropped at `Sym`'s numeric channel (`sym.rs:5987`), every row of the head stayed green (12 integration rows with `probe`, 288 lib rows): over a box the read door reads the claim again and gives the same answer. At `Sym<f64>` there is no box, and the claim would be undecided between ε and Kε. My row `a_claim_at_a_point_of_the_symbolic_scalar_is_the_values_own` is green at the head and red under that mutant. Worth taking.
2. **NOTE, DEMONSTRATED (survivor). `settled`'s reading of a method's enclosure alone under a claim is pinned by no row.** `sym/read.rs:386` (`alone`), made two-sided: all rows green. The sentence the fix added to `settled`'s doc ("That covers a claim's `Zero`…") rests on inspection. By inspection it is sound: after a moved bracket the truth is in `e`, and `e.lo ≥ −ε` is the claim. Reaching it needs a moved bracket, which only the crate's own rows can build; I did not write one.
3. **NOTE, BY-INSPECTION. A held claim still pays the identity test at `Sym`.** `sym.rs:6006-6030`: a numeric `Zero` goes on to `discharge_checked`, and for a claim the answer is `Holds` either way and the `as_proven` margin is dropped by `Kept`. Not a regression (the old head asked it too). Not measured.
4. **NOTE, BY-INSPECTION. In a deferring session a held claim is put on the list and can never be asked for** (`sym/deferred.rs:113-123`): an entry and a process-wide index spent per held claim. The doc says so; nothing but `Kept` dropping the margin keeps it true.
5. **NOTE, BY-INSPECTION. The sample does not carry the claim bit**, so `tools/k-lint` tells a claim's zero from a coincidence by `|m| > band_zero` alone (`tools/k-lint/src/lib.rs:570-573`). A claim held within ε on the allowed side (say +0.5ε) is tallied as using half of ε, though by the door's own doc it is no reading of ε either. The litmus pins that tally (`Some(0.5)` at −0.5ε, `Some(1.0)` at ε).
6. **NOTE, BY-INSPECTION. `Decide` is not sealed.** Nothing outside `geom-core` can build a one-sided `Against` (private fields, `a_claim` is `pub(crate)`, `From<Band>` sets `claim: false`), read its band (`band()` is `pub(crate)`), or hand one to a door (`decide`, `decide_flagged`, `decide_across` take `Band`). A `Decide` impl written outside the crate would receive one from `decide_bound` and could keep it and pass it to another scalar's `sign_within` directly. There is no such impl today (`f64`, `Interval`, `Dual`, `Sym`, `Probe`, all in `geom-core`).
7. **NOTE, environment.** `clearance_refusals_say_what_they_found::a_named_scope_asks_what_a_name_denotes_before_how_many_answer` overflows its stack under plain `cargo test` at dev (2 MiB threads); green with `RUST_MIN_STACK=8388608`, which `scripts/rustc-test-crates-opt0.sh` sets. Not this PR's.

## Claims

1. **One claim is one decision at every instrument: held.** `classify_bound` (`k_stats.rs:1772-1784`) builds `Against::a_claim` once and calls `classify_quoting` once. My two formerly ignored rows (`a_claim_is_one_decision_in_the_shape_report`, `a_claim_leaves_one_sample_at_the_recording_scalar`) are un-ignored with the assertions I wrote; the merge only renamed `"claim"` to `Asked::Claim`. Green, with the author's `…in_the_sessions_counts` row. Verdict/escalation log: `a_claim_over_a_box_logs_one_record` green.
2. **No two-sided band moved a bit: held.** By inspection the one new arm in each of `f64` and `Interval` is guarded by `claim`, false from `From<Band>`. By row: the band's rule written out again over a lattice of ends (each edge ± an ulp, both sides, infinities), held at `Interval` (sign, `terminal_sliver`, refusal's band), the `decide` door, `Dual` over each, `f64`, `Sym` over a box and at a point, and `Probe` (sample for sample); also a two-sided reading taken right after a claim on the same margin. I compared against the rule and not against the base's binary (the base tree was not built).
3. **The bit cannot be lost or gained: held**, with finding 6. Bit dropped at `Dual`: red. At `Probe`: red (2 rows). At `Sym`'s read call and at `settled`'s meet: red (2 rows each). At `Sym`'s numeric channel: green before my row, red with it (finding 1). No wrapper rebuilds a `Band`: `Probe` reads `against.band()` for the sample's two widths only, and `Allowance::apply` passes `against` whole.
4. **`Sym`'s shortcuts read the side: held by inspection, one arm unpinned (finding 2).** `settled` cannot settle a claim that the whole margin would fail: unmoved, the truth is in the meet `x`; moved, a `Zero` needs `e` alone. `defer` hands back the numeric answer, a claim's among them, and outside a box-less deferring session nothing reads it two-sided. A sign asked of the same margin in the same session after a held claim is the band's alone (row).
5. **What a held claim's sample says is true: held.** k-lint's litmus green (3 rows, the new one among them): nothing flagged and no tally from ε⁺ to Kε⁻. `margin_watch`: one hit at the claim's own margin for ε⁺, (ε+Kε)/2, Kε⁻, 0, −0.5ε (my row). See finding 5 for the tally inside ε.
6. **The merge kept the tighter reading and dropped only what the door replaces: held.** `decide_one_sided` and `Bar` are gone from the tree (the remaining `Bar` is `validate.rs`'s). The three lower-bound sites (`apart_by_support`, `parted_in_depth`, `apart_about_loci`) are on `Ask::cleared_from_below`, whose `Clear` is `Bar::at` for a non-strict lower bound, and `Bar::past` (definitely positive) for the strict question and for an upper bound: same bound, same strictness, at 10161's typed sites. Sweep and verifier are `Ask::reading_at`. The door equals `decide_one_sided` over my lattice, log records included (`the_door_answers_as_the_reading_it_replaced`, still green after the merge's rename). Of 10161's rows: `the_one_sided_reading_turns_at_the_bands_zero` is deleted with its function (its cases are `k_stats`' `a_claim_on_a_bound_turns_at_the_bands_zero` and my lattice); `a_wall_at_its_required_clearance_holds` is unedited and green; `a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone` was replaced by the PR's `a_band_costs_the_larger_of_its_bounds_not_their_sum` at the earlier merge and is on main still. **I asked that pose of the merged head**: 10161's row, verbatim, appended to the file, is green at K=10 and K=7. So no pose of 10161's that I found goes unanswered, but that one is answered by no row of the PR's own.
7. **The cue is the verifier's reading, and removing it reddens a row: held.** `wire.rs:3687` is `Ask::Within { bound: upper }.confirms(reach, b)`, the table itself. Cue removed: 2 red of 71 (`m10_6_clearance_assertion_interval::the_drive_answers_each_certified_leaf_through_the_assertion`, `…::an_undecided_clearance_is_not_split_on_a_variable_beside_it`).
8. **The three rows read the band, and pass at K≠10: held.** `CAD_AMBIGUITY_K=7` (the band's ratio printed as 7 in-run): `k_stats::tests::a_claim*` (4), `clearance::claim_rows` + `bound_tie_rows` (4), `a_claim_is_in_doubt_only_past_its_bound_interval` (3), `m10_10_the_plates_ceiling_is_the_flip`, the tube rows: green. `claim_rows`' strict rule (`clearance.rs`, the `strict` arm) is still written by hand, over `band()`'s widths.

**Not settled:** the moved-bracket arm of claim 4 (finding 2); claim 2 against the base's binary; nothing else.

## Style

Questions exercised: Q1 (parallel roles), Q2 (comments doing the code's work), Q4 (is it still true).

- (sure) `Against`'s doc says "`decide_bound`'s body is its one caller". The caller is `classify_bound`, shared with `decide_bound_flagged` (`predicate.rs:484`).
- (sure) `Interval`'s `Decide` doc still lists the regions as if "anything else is `Indeterminate`"; only `f64`'s doc got the claim sentence (`interval.rs:1548-1556`).
- (likely) Q1: the rule now has three spellings: `Against::holds_from` with the classifiers' arms, `test_support::claim_on_a_bound`, and `claim_rows`' `Says` with its hand-written strict arm. The second is an oracle by design; `Says` duplicates `Option<Kept>`.
- (likely) Q2: `deferred::defer`'s "asked for by no one" and k-lint's "only a claim on a bound makes one" are invariants held by a type two crates away (`Kept` has no margin; the sample has no claim bit). Findings 4 and 5.
- (unsure) The cue builds `confirms`' error `String` and drops it; `Ask::reading` would do, were it public.
- (unsure) `holds_from` takes the lower end; in `Interval` it sits after the Positive/Negative arms, so the order of arms is part of the rule. A comment there would help the next reader.

## What executed

At the head, dev, `/home/user/review-target`: geom-core `--test all` (claim files): 11 green, 13 with `probe`; lib `k_stats:: predicate:: sym::`: 281 green, 288 with `probe`; topo `clearance::`: 211 green in 41 s; the K=7 runs above; editor-core 71 rows (claim file, `m10_6_clearance_assertion_interval`, `a_band_*`, tube, plate ceiling, bvh prune, refusals, `m10_6_r1_probes_interval`, `r1_assertion`): green in 97 s with the stack size set; `tools/k-lint` litmus: 3 green. Mutants were switched by an environment variable in one build: `dual`, `symnum`, `symread`, `probe`, `settledx`, `alone`, `door` (read door's last arm; green, it moves counts and the refusal's text only), `nocue`.

Not executed: the sweep slow rows and parity rows (yours), the full editor-core and topo suites, clippy, hosted CI, the base tree.

## Deviations

- Over the 45 minutes, mostly on editor-core's test build.
- The editor-core runs (71 rows, cue mutant, the ported row) were on the build that carried my switches, with the switch off for the green run. The switches are reverted and the tree is clean; my geom-core rows were re-run on the clean tree, the ported editor-core row was not.
- Nothing on GitHub but the pushed rows branch.
