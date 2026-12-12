REVIEW B — PR 8532 at a581ae02: APPROVE-WITH-FIXES

No MAJOR. No wrong value found: one slot is byte-identical to the merge base on my differential, every production mutant I planted goes red in some row once my rows are in, and the gate is green on this exact SHA. The fixes are one corrupted doc line, stale text, and four formula sites that no row of the PR could fail on.

## MINOR
1. **DEMONSTRATED. Four formula sites the body lists had no row that can fail at K slots.** Env-switched mutants, each identical to the head at one slot, against every `dual::tests::*`, `interval::tests::*`, `dual_slots::*`, `m10_4_seed::*` and `store_rows::*` row of the PR: all green.
   - `SpanLocate::enclosure_hull` reading the other operand's slot 0 (`dual.rs`).
   - `SpanLocate::plain_constant` reading slot 0 only (`dual.rs`). The live failure would be a number moving in slot 2 taken for a constant.
   - `SolveScalar::zero_everywhere` reading slot 0 only (`eval/mod.rs`).
   - `store.rs` dt/dp giving every slot the first slot's ∂F/∂p. The 14 existing store rows are one-slot, and the corpus row never reaches the lift with a live tangent past slot 0.
   The code is right by inspection at all four. My pushed rows go red under each.
2. **DEMONSTRATED. The merge corrupted a spec citation.** `editor-core/src/eval/memo.rs:30`: "(spec D2/D4)" became "(spec D4/D4)". `git show --cc a581ae02` shows it as the merge's own line: the `D2`→`D4` alias rename for the K = 2 trim hit unrelated text. I read every other line the merge wrote in `crates/`; it is the only collateral.
3. **DEMONSTRATED (measured on the tree). The evaluator-level rows run K = 4 at f64 only.** K = 8 is covered only at the scalar level (my "`zip` wrong past slot 3" mutant reds the author's K8 kink rows but no corpus row). `Dual<Interval, Slots<_, K>>` was never run through the evaluator, because the fixture's tangent digest was implemented for `Dual<f64, D>` only. For the same reason the body's 1,039-run differential is f64 only. Both pushed as rows; both green.
4. **BY-INSPECTION. Stale text that now misstates the code.**
   - `eval/mod.rs:5697-5699`: "exactly one binding gains tangent 1.0, checked here".
   - `dual.rs:4-7`: "the derivative … with respect to one scalar parameter".
   - `dual.rs:226`: "seed a parameter with `Dual::variable`, evaluate, read `deriv` out". The same file now says a slot means nothing without the evaluation's statement.
   - `m10_4_seed.rs:333`: "two slots carry both", asserted at a four-slot type.
   - PR body, "The tangent's shape": "`SlotCount<K>: Compiled`, which holds for 2, 4 and 8 only". The tree compiles {4, 8}.
5. **BY-INSPECTION. Claim 9: the cost claim is neither guarded nor reasoned at its site.** The figures that chose {4, 8} exist only in the PR body. `impl Compiled for SlotCount<4|8>` (`dual.rs:371-374`) gives no reason, `dual_slots::timing` is `#[ignore]`, and no register re-takes it. The unit file still says "It owes: build time at each compiled count" and has no figures. Style Q6: disclosed, unscheduled.

## NOTE
6. **DEMONSTRATED. One slot is unchanged (claim 1).** Same harness in both trees, fixture patched on the base to feed the tangent. 1,198 one-slot runs: 1,039 at `Dual64` (all 35 corpus documents, unseeded and seeded on each continuous parameter) and 159 at `Dual<Interval>` (die, cut_cylinder, measured_web, loft_prism). 26,112 node lines of value and tangent digest, content key and a hash of the failure's Debug text: `cmp` identical. 7,147 seeded lines differ from their unseeded word, so tangents are live. Limit: no node in the set failed, so "no refusal moved" rests on the green `m10_4_seed` rows and a read of `seed_env`.
7. **DEMONSTRATED. Kinks (claim 3): an f64 kink row can fail.** "The decision applied to slot 0 only" (in `Kink::apply`) reds `every_slot…_at_f64`, `…_at_interval`, the proptest and the corpus row. Should the decision read a tangent: no. The `*_kink` methods take values only, which is tighter than the old `*_deriv` signatures. The Interval arms (First/Second/Hull/Scaled, with the decoration cap) match the old expressions line for line, by reading.
8. **DEMONSTRATED. Memo (claim 7).** "The key feeds only slot 0" reds the author's memo row as it stands, and my key row. A prior of another count is a compile error (the `memo.rs` doctest pair ran in CI on this SHA). Other seeding orders: over runs seeded (p,q), (q,p), (p), (q) on 8 documents, every node with one content key in two runs reads the same word in all four slots.
9. **Seeding (claim 5).** Repeated parameter: `Seeding::of` returns Err. Discrete, absent or non-free: typed, before the capability check. Past the count: `SlotUnrepresentable` on every node. Empty: the build. I found no swallow path: `seed_env` has one caller, which returns `refuse_seed`; `Seeding::tangent` returns `NotCarried`, which stackup maps to `BindingViolation::Options`. Read, not mutated.
   - Not in the tree: n > K chunking. Nothing splits a request; today it refuses. The body says "expressible", the dispatch says "splits".
   - Not run by any row: past the count at a K-slot scalar (5 parameters at K = 4).
10. **Readers (claim 6).** The only production tangent reader is `stackup.rs` `Record::read`, now by parameter. Swept `.deriv`, `Dual64|DualInterval|Dual<` and `seeding` over editor-core, pncad, pncad-py, demos, tools and benches: nothing else outside test code. Blind to: a destructuring `Dual { value, deriv }` outside test files, and readers generic over `Tangent`. viewer's `EvalRequest.seed` is a memo prior, unrelated.
11. **BY-INSPECTION. Bounds (claim 4).** `impl<T: Real> Tangent<T> for T` (`dual.rs:331`) admits `Dual<Sym<f64>>`, `Dual<Dual64>` and `Dual<Dual64, Slots<Dual64, 4>>` as tangent-carrying types with `still`/`seeded`/`slot` and the five operators. They are not `Real`, as the pins say, and the base had the same breadth, but the module doc's "Nothing else is a dual" has no sentence for them. No per-count arm in any impl; the unbounded `D` on the seal impls matches the unbounded `T` before.
12. **Gate (claim 11).** Runs 49025270347 (CI) and 49025270329 (closure) are both on a581ae02, completed, success; no non-success step in any job that ran. The slow-set job ran `dual_slots::*` (36 s, 102 s) and the python suite passed. The new compile-fail doctests appear in the test job logs as "compile fail ... ok".
13. **Cost re-measure: partial.** I did not build release (a cold build is over an hour on this box). At the test profile (opt-level 1), two rounds, medians of 3, corpus sums: one slot 1248 / 1300 ms, K4 1871 / 1907 (1.47–1.50×), K8 2816 / 2953 (2.26–2.27×). That binary carried my mutant switches (a `OnceLock` read in every multiply and `zip`), so the ratios are inflated. This neither confirms nor refutes 1.29 / 1.74.
14. The corpus has documents with up to 106 continuous parameters (die), so ⌈n/K⌉ is 14 builds at K = 8 there. For the request unit.

## Spec deviations
Reported in the body: `SlotCount<2>` dropped; the run-time slot refusal; the differential not kept as a test. Silent: none found beyond MINOR 3 and the chunking wording.

## Rubric
- **Idiom/structure 4.** One formula per site over `Tangent`; a kink is one value-only decision. Deductions in Style.
- **Test quality 3.** The scalar rows are strong and red under four mutant classes, but four listed sites had no failing row and the evaluator rows cover one count at one scalar.
- **Doc/comment honesty 3.** D4/D4, three stale statements of the one-seed premise, a measured claim with no home in the tree.

## Style
Exercised Q1, Q2 (text, not blame), Q3 (mutants), Q4, Q5, Q6, Q7, Q8 (`dual.rs` read: header, all production code, the slots tests; older test modules skimmed).
- `dual.rs:249/274` and `258/281`: `still`/`constant` and `seeded(_, TangentSlot(0))`/`variable` are two spellings of one constructor each. The body's reason (path inference of `D`) is real; it still leaves two names per idea. **sure**
- `dual.rs` `Tangent::SLOTS`, `analysis.rs:591` `SeedScalar::SLOTS`, `Slots`' `K`: three statements of the count. `seed_env` (`analysis.rs:898`) branches on `SLOTS == 0` and then on `seed` returning `None`, two answers that only convention keeps in step. **likely**
- `dual.rs:585`: `tangent_hull` at f64 returns NaN for an arm f64 never builds; `Kink::Hull` is constructible at f64. An unreachable state kept total, where `[unrepresentable]` would type it out. **unsure**
- `dual.rs:969`: `copysign_kink(..).apply(self.deriv, self.deriv)` passes the tangent twice because `apply` is two-operand. **likely**
- `dual.rs:916`: `a / (r + r)` forms `r + r` in every slot, while the module doc and the body say value-side factors are computed once. Bits unaffected. **sure**
- `dual.rs:293`: `TangentSlot(pub usize)`, with a slot past the count answered by `Option` at run time. The author's reason holds for `EvalOptions`; it does not obviously hold for `Dual::seeded` / `Tangent::unit`, which know `D`. **unsure**
- `dual.rs:369`: `Compiled`, re-exported as `geom_core::Compiled`, says nothing about slots where it is used. **likely**
- `eval/mod.rs:218`: `Evaluation::seeding()` and the public `deriv` field. "Readers ask by parameter" is a convention, since `x.slot(TangentSlot(0))` still compiles everywhere. Class: the next reader (the request unit) is where to look. **likely**
- `analysis.rs:841`: "is seeded in derivative slot 1 and this evaluation scalar carries 1" puts a 0-based index beside a count. **likely**
- `interval.rs:1764` and the f64 pair: `max_kink` is `min_kink` "mirrored", four near-copies. Pre-existing shape, re-spelled here. **sure**
- `tests/fixture/value_channel.rs` `feed_node`: a failed node digests as the constant 1, so no digest row (mine or the author's) can see a refusal change kind. **sure**
- `dual_slots.rs`, `m10_4_seed.rs`, the `memo.rs` doctest: the four-slot type is spelled out locally in each (`Dual4`, `D4`, the full path); there is no alias beside `Dual64`. **likely**
- `dual.rs:1290-1297` (pre-existing): "*at least for now* is part of the ruling … shut, not nailed shut", against DL1's "the hedge closes … permanently". Not this unit's, found on the whole-file read. **likely**
- `tangent_digest_nodes` beside `value_digest_nodes`: a second walker differing by one field set. Small, and the kind that drifts. **unsure**

## Executed
- Worktrees at a581ae02 and 6de718b2, my own target directories, CI's profile.
- The one-slot differential above, in both trees.
- 11 env-switched mutants in one build: kink on slot 0 only; `splat` for `unit`; `each` stopping after one slot; `Mul` reading the other operand's slot 0 (the author's class, reproduced red); the hull reading slot 0; the key feeding slot 0 (the author's, reproduced red); `zero_everywhere` slot 0; store dt/dp slot 0; a seed landing in slot^1; `zip` wrong past slot 3; `plain_constant` slot 0. Each against geom-core's dual and interval tests, `dual_slots::*` and `m10_4_seed::*`; the store mutant against `store_rows::*`.
- After reverting every mutant: a clean rebuild; the PR's rows and mine green (114 + 15 tests); `cargo fmt --check`; clippy `-D warnings` on geom-core, all targets.
- Not run: clippy on editor-core and geom-brep test targets with my rows; clippy in the outside roots (CI's lint and tools jobs are green on the PR head, which does not cover my rows); the full suites (they ride the gate, verified above); a release timing.

## Rows pushed
`<B's review branch>`: the frozen head plus rows only, no production change.
- geom-core `dual::tests::slots::the_span_hull_and_the_plain_constant_read_every_slot`: red under the hull reading slot 0, `plain_constant` slot 0, and `each` short-circuiting.
- geom-brep `curve_face::store_rows::a_crossing_stored_at_four_slots_carries_each_slots_one_slot_tangent`: red under dt/dp taking slot 0's ∂F/∂p.
- editor-core `dual_slots::`
  - `a_solves_zero_test_and_angle_read_every_slot`: red under `zero_everywhere` slot 0, `each` short-circuiting, `splat` for `unit`.
  - `slot_i_of_an_eight_slot_build_…` (six documents; slow set): red under `zip` wrong past slot 3, and the K4 row's mutants.
  - `slot_i_of_a_four_slot_interval_build_is_its_one_slot_interval_build` (2 s): red under `splat` for `unit`, `Mul` reading slot 0, a seed in the wrong slot.
  - `nodes_of_two_seedings_with_one_content_key_agree_in_every_slot` (slow set): red under the key feeding slot 0.
  - `the_corpus_carries_a_derivative_in_two_slots_of_some_node` (slow set): red when the corpus rows would be agreeing over nothing.
- `fixture/value_channel.rs`: the dual digest impl generalised to `Dual<Interval, D>`. `.config/nextest.toml`: the three slow rows added to the PR's own slow-set line; `check-slow-set-names --selftest` ok.

Holding for a delta read.
