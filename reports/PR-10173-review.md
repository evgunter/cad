# Review: PR 10173 at `0ecd49c3269cb017f63f3399b1af9352ec75447c` (lane `scalar/review-allowed-side`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The door answers as `[verdicts.bound]` says at every scalar I tried, no table cell is unpinned, and no definite answer of 10161's helper moved. The fixes are one instrument defect and doc touch-ups. Two things did not get done: **the base tree never finished building here** (the `topo` test binary was killed for memory at four jobs, and the retries ran out of time), so nothing below is a base-against-head run; and I ran over the hour and a half.

Rows: branch `scalar/review-allowed-side`, commit `bfc7eadcd`, one file `crates/geom-core/tests/a_claim_reads_alike_at_every_scalar.rs` (4 green rows, 2 ignored rows that are red on this head by design).

## Findings

1. **MINOR · DEMONSTRATED · sure. One claim is two decisions to every instrument but the verdict log.** `classify_bound` (`crates/geom-core/src/k_stats.rs:1766`) calls `sign_within` twice where the first reading is undecided. The log gets one record, as claimed. The other channels get two:
   - **Shape report** (`sym::report`): a claim over `[-0.5ε, 40ε]` at `Sym<Interval>` that holds records `("claim", Indeterminate)` then `("claim", NumericZero)`. Row `a_claim_is_one_decision_in_the_shape_report` (`--ignored`). A blocked decision is reported for a claim that held.
   - **Recording scalar**: a claim 3ε inside at `Probe` leaves `Indeterminate` at 3e-9 and `Definite(Zero)` at margin **0.0**, a margin nothing measured. Row `a_claim_leaves_one_sample_at_the_recording_scalar` (`--features probe -- --ignored`). The K population at `assert_bound` then counts a refusal for a claim that was answered.
   - By inspection: `Sym::decide_sign` (`crates/geom-core/src/sym.rs:5963`) counts two decisions and mints a `min` node for the second.
   The door's doc discloses only the probe sample, as if harmless. Nothing in the kernel reads these to decide, so no verdict is wrong.

2. **NOTE · DEMONSTRATED (mutant) · sure. The `eval/wire.rs` change is no fix: both spellings are undecided on every enclosure that reaches it.** `BoxDependent` is raised only where `reach.lo ≤ bound.hi` and the verifier was undecided (`crates/editor-core/src/clearance.rs:2424`), so `reach.hi > bound.lo + ε`. On that set `decide(reach − upper)` and `decide_bound(upper − reach)` are both undecided and never terminal. Mutant "cue two-sided again" (`wire.rs:3638`): 64 of 64 selected rows green. Mutant "cue removed": `the_drive_answers_each_certified_leaf_through_the_assertion` red. So the cue is pinned and its spelling is free. The PR body's "Fixed here" overstates it; the only difference is the mirrored margin on the escalation.

3. **NOTE · BY-INSPECTION · sure. The ends.** The clause says `≤` fails "more than K·ε past"; the door fails at K·ε exactly (`Kept::Fails`' doc says "or more"). That is `decide`'s own edge at every scalar (`predicate.rs:4039`, `interval.rs:1536`), not this PR's choice. My row holds it to the ulp on both sides of ε and of K·ε.

4. **NOTE · DEMONSTRATED · likely. A bound exactly ε past the gap is rounding's to decide.** Head probe, blocks 0.4 apart, `≥ 0.4 + 1ε` at a point: no verdict after 65,535 splits and 36 s (debug). The tube at the same offset holds in 0 splits. `0.4 + 1e-9` rounds an ulp past ε. This is the frontier that `work/clear/a-wall-in-the-band-past-its-required-clearance-refuses-by-budget.md` already tracks, reached one ulp early. No row pins either answer at exactly ε on a document.

5. **NOTE · BY-INSPECTION · sure. No volume is touched.** `Claim::Value` reaches `decide_assertion` for `Distance`, `Angle`, `Gap` and `Solids` only (`measure.rs`, `MeasurePrimitive`). A count's margins are whole numbers. The angle moves as the unit said. `topo::props` has no diff.

## Claims

1. **Held, demonstrated.** `the_rule_holds_at_every_end_at_interval_and_its_dual`: 21 ends (each band edge and its two ulp neighbours on both sides of zero, ±0, ±1, ±∞), every ordered pair, at `Interval`, `Dual<Interval>`, and points at `f64` and `Dual<f64>`. Open results equal `decide`'s refusal. `the_rule_holds_at_the_symbolic_scalar`: parameters over boxes, the mirror claim, a form that is zero (holds both ways), `w·w` over `[-1, 1]` (holds, by the read door; its negation is open). Poison and one-sided infinities behave. **`past_zero` on a dual:** the derivative goes through `min_kink` and nothing reads it; the returned margin is the first reading's.
2. **Held against 10161's helper, demonstrated; against main, not run.** `the_door_answers_as_the_reading_it_replaced` copies `decide_one_sided` and compares answer, record and refusal over the same ends, for a lower bound, an upper bound, the `at` bar and the `past` bar. Refusals are equal, margin and `terminal_sliver` included (mirrored for `≤`).
3. **Held, by inspection.** Assertion and clearance are both `Node::Assertion` payloads (`wire.rs:3516`), left out by `certifies` (`drive.rs:598`). `difference` walks only nodes whose certifying rows differ (`drive.rs:2391`). At-rest readers take `Holds` payloads, never logs (`at_rest.rs:1071`, `pieces.rs:299`). `Verdict` carries no margin. The cue only ever logs an escalation (finding 2). Not held for the two instruments of finding 1.
4. **Held.** A length's `=` is `decide_flagged`, unchanged. Both one-sided claims hold exactly where `decide` reads Zero (PR's row, and mine at `Sym`). Mutant "`=` one-sided": `a_length_is_in_doubt_only_past_its_bound` red, and only that row of the 64.
5. **Held, demonstrated.** Six cell swaps of `Ask::read_at` (`clearance.rs:960`), run over all 193 `clearance::` rows: `Below` Holds→Answers 8 red; `Below` Fails→Clear 8 red; `Within` Holds→Clear 3 red; `Within` Fails→Answers 3 red; strict Zero→Clear 12 red; strict Negative→Clear 17 red. `claim_rows::the_strict_question_keeps_the_whole_band` is red in all six.
6. **Held, by inspection and mutant.** Under a claim the gaps are read off cells, not parts: `parted_on_faces` and the `parts` flag need `injective`, which is the strict bound only (`clearance.rs:2966`). So each gap is a true lower bound, and `L ≥ c − ε` gives `d ≥ c − ε`. For `≤ c`, `Clear` needs `L − c ≥ Kε`, as before. Mutant "a gap's `Answers` clears too": 23 red. Mutant "gaps two-sided under a claim": `claim_rows::a_clearance_…` and `bound_tie_rows` red.
7. **Held by inspection and mutant; no log diff against base.** The strict arm is the same `decide` at the same site on the same margin, called once where it was once (`definitely_positive` was a bare `decide`). Mutant "strict one-sided": 20 red. All 193 `clearance::` rows green on the head.
8. **Held, by inspection.** No hunk touches `least_distance`, `min_separation` or `Bracket::read`. The cue: see finding 2.
9. **Not settled against base.** Head alone: `≥` from 20ε inside to ½ε past holds in 0 splits, on the tube (about 2.5 s debug, flat) and on the blocks at a point and at the box's minimum (about 0.2 s, flat). What would settle it: the same probe on the base tree (the probe file is in the report's "executed" list; it needs `-j2` there).
10. **Held, by inspection.** Raised iff the least-reaching station pair's enclosure has `lo ≤ bound.hi` and `hi > bound.lo + ε`. "May be … may" is true of all of them. It can be raised where every member holds, three ways: a bound correlated with the gap (the PR's row), a loose enclosure, and a closest pair that changes over the box (each fixed pair reaches past, the minimum never does).
11. **Held.** The only user sentence that says "past its bound" is the `CLEARANCE_MARGIN` sliver (`clearance.rs:1684`), built only from a terminal escalation, which the door gives only for an enclosure wholly in `(−Kε, −ε)`. An enclosure that also reaches the allowed side is never terminal and gets the budget or box-dependent sentence. The assertion's sentence ("not separated at this tolerance") does not say "past". `=` on a clearance is two bounds, each past its own.
12. **No third found.** Searched `decide*` calls near bound/limit/least/most in `editor-core`, `verbs`, `sweep`, `pncad`, and the relation readers. The at-rest `QuietBound` and `QuietContactBound` hold an author's bound against zero, which Zero and definite answer differently. Counts compare whole numbers. Blind spot as the PR says: a raw compare outside the funnel.
13. **Held, with one gap.** Old pose → where its new answer is held: tube `≥ 0.5` → `the_tubes_gap_…` and `the_cost_curve_is_measured_…`; blocks `≥ 0.4` → `the_fold_is_the_same_…` (`at_the_gap`); comb `≥ 0.5` → `the_cost_curve_is_flat_…` (`kept`); slab 5ε inside → `r1_assertion_…`; bricks on the bound → the `sweep` row's `nearer = 0` arm (**not run by me**). Gap: the prune row's old pose (`≥ c` at `c + 5ε`) is only described in a comment there; the nearest pin is `claim_rows` at 3ε.
14. **Held, one stale line.** DESIGN: only the *Not yet* went. Audit F16 and F17 match the code. Stale: `clearance.rs:147` still gives `CLEARANCE_MARGIN` as `d − c` alone.
15. **Held, demonstrated**, over about 700 enclosures to the ulp (claim 2's row), one record each. For `≤` the record's sign is mirrored (the door reads `c − d`); the sweep's log is not read by sign anywhere I found.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The two that matter most are marked ★.

- ★ **Q1/Q2, likely.** `crates/editor-core/src/eval/wire.rs:3632` re-derives the verifier's margin by hand, and its comment promises it is "undecided here as it was there". Nothing enforces that. It drifted once already, and the repair was a second hand-written copy of the orientation. Class: a reading repeated beside the reading it mirrors. I would also look at `with_material` (`clearance.rs:9537`), which rebuilds an `Ask` from the bound by hand.
- ★ **Q3/Q1, likely.** The clause is written out three times in tests with `1.0` and `10.0` as literals: `k_stats.rs:3580`, `clearance.rs:13958`, `a_claim_is_in_doubt_only_past_its_bound_interval.rs:28`. All three are right only at K = 10, and K is set per run (`ENV_K`). My row reads `band.zero()` and `band.escalate()`.
- **Q2, likely.** `decide_bound`'s doc says a node that places something must not read this door, or it parts from its witness. No gate holds callers to claims; `reader_door_catches.py:50` only lists it as logged.
- **Q5, sure.** `classify_by`'s header and `decide`'s doc say a margin's sign is read in one place. The two `sign_within` calls of the one-sided door sit in `classify_bound`'s closure; `classify_by` takes any `read`. The funnel's one-site property is now a convention between two private functions.
- **Q7, unsure.** A second-reading hold returns `Decided { Zero, margin: whole margin }`: a Zero whose margin lies outside the zero band. The door drops it, but `margin_watch` notes it.
- **Q7, unsure.** `clearance.rs:1680` picks the sliver sentence by comparing the site name to `CLEARANCE_MARGIN`. Which reading a site got is inferred from its name.
- **Q4, unsure.** `ClearanceBound::zero_discharges` (`clearance.rs:887`) now means "is read one-sided"; its doc still speaks of a definite Zero.
- **Q1, unsure.** `decide_bound_flagged` repeats `decide_bound`'s two-line body.
- **Q2, unsure.** A PR number in a test doc (`m10_5_clearance_interval.rs`, "PR 8948").
- **Q6, sure.** Disclosed and unscheduled: the filleted box of `a-wall-exactly-at-its-required-clearance…` was not driven. The 273-answer table in the PR body is a one-off; `a_claim_on_a_bound_is_undecided_only_past_it` is what goes red if a definite answer flips, so it owes nothing more.

## What I executed

- Built the frozen head (`geom-core`, `topo`, `editor-core` test binaries). Base: built `geom-core` through `editor-core` libs, never the test binaries.
- PR rows on the head: `k_stats::tests::a_claim_*` (4), `clearance::claim_rows` (3) and `bound_tie_rows` (1), all 193 `clearance::` rows of `topo`, and 64 `editor-core` rows (the new file, `m10_2_r1_probes::r1_assertion…`, `m10_6_r1_probes_interval`, `an_upper_bound_over_a_box…`, `the_drive_answers…`, `the_tubes_gap…`, `the_bvh_prune…`, `clearance_refusals_say…`). All green.
- Mutants, switched at run time in one build: door (second reading dropped, `max` for `min`, Zero fails, sides swapped), all red in `geom-core`, and 4, 19 and 8 red of the 64 document rows for the three run there; the six table cells and three gap and strict mutants above; `≥` swapped (8 red), `≤` swapped (1 red, the PR's length row), `=` one-sided (1 red); the two cue mutants.
- A cost probe on the head (`clearance_at_dials`, tube and blocks, `≥`, k from −20 to 1 ε), cut off at 100 s; `≤` and `=` did not run.

Not executed: anything on the base; the `sweep` row; the parity rows; `measure::tests` (lib binary not built); hosted CI not consulted, so the PR body's run table stands unchecked.

## Deviations

- The PR body is of `b7cd941c775`; the head is `0ecd49c32`. I reviewed the head's diff and did not check what changed between the two.
- "Fixed here: `eval/wire.rs`" is a re-spelling with no effect (finding 2). Better than leaving two orientations, owes nothing.
- The door's double reading is disclosed for the probe only and judged harmless without a row (finding 1). Owes a fix or a tracker row.
