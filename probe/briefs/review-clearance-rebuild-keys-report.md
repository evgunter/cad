# Review: PR 8427 `boxfinish/clearance-rebuild-keys` at b7f7d5e758 (merge base a05891b645)

**Verdict: APPROVE-WITH-FIXES**, conditional on a hosted green that did not exist when I looked (see claim 7). The guard is correct on everything I could build against it. The fixes are to the rows and to the account, not to the guard.

Reviewer rows: `boxfinish/review-clearance-rebuild-keys` @ `c0ec862f515` (one commit on the frozen head, test file only; fmt, clippy `--tests --all-features -D warnings` and `work.py lint` clean; module 23/23 green on head).

## MAJOR
None.

## MINOR
**M1. A guard holding only ONE seat's key survives both of the PR's rows.** DEMONSTRATED, sure.
- Planted in `eval_node`: compare `rebuilt[0]` only, then `rebuilt[1]` only. Both PR rows stay green under each.
- Reason: in `stacked` the second seat is a slid copy of the edited extrude, so both seats' rebuild keys move together.
- My rows move one seat alone and bite: `..._second_seat` is red under "first seat only", `..._first_seat` is red under "second seat only".

**M2. The construction is built under the tolerance, and the stated reason it had to be is wrong.** DEMONSTRATED, sure.
- The PR's row shows a served distance wrong by about 1.2e-10 m at ε = 1e-9: two answers a user would call the same.
- At a box half a metre wide the defect is ordinary. Two blocks, the copy slid up by a DEFINED length `g = 1.4 m + 1 m·t`, redefined `1.4 m + 1 m·t·t/0.5` (`DocEdit::DefineVar`), `t ∈ [0, 0.5]`: every node's content and naming key agrees over the two documents.
  - Merge base: `reused 4, recomputed 0`, served 0.65 m where the document's own run gives 0.525 m.
  - Head: `recomputed 1`, 0.525 m.
- The unit's own example builds. `t` against `4 − 3/t` over `t ∈ [1, 3]`, nominal 1: every key agrees to the bit. Merge base serves 2.4 m for 2.9 m; head is right. The body's "was not tried, since division rounds outward" and the unit's "outward rounding may not give" are both settled: it gives.
- The defect is reachable through a variable's definition, not only a slot's expression. The extrude's width limit (body: "refuses its walls' end at 2⁻⁶") I did not check; a slide has no such limit.

## NOTE
**N1. "A verdict that cites no pair reads nothing of the rebuild" is not true of two refusals.** BY-INSPECTION, likely (the sentence is false); unsure (whether a wrong serve is reachable).
- `EngineRefusal::BoxDependent` and `WitnessUnverified` are raised from the verifier's read of the rebuild (`topo/src/clearance.rs:2271-2281`, `:2307`; `wire_clearance`'s `closest_pair` closure). They cite no pair, so `clearance_pair` is `None` and they are served on neither the point nor the seats' keys.
- Same on main; not a regression. The sentence is in the body, in `eval/mod.rs:6691-6693` and in `clearance.rs:425-427`.
- One probe (copy slid sideways by the redefined `g`, `clearance ≤ c` for 45 values of `c` from 0.39 to 0.61) found the same refusal fresh and served at every `c`. I have no red.

**N2. `[None, None] == [None, None]` agrees.** BY-INSPECTION, sure.
- The body's "the guard compares it whole, so a pair with an unrecorded side is never served" is not what the code says.
- Unreachable today: a pair is cited only where `Witnessing::bodies` read a value at both sides, so `wire_clearance` records `Some` twice; the query door's `[None, None]` reports enter no memo.

**N3. Two reports of one pair from the two doors now always compare unequal** (`None` against `Some`). BY-INSPECTION, sure. Nothing in the tree compares them.

## The seven claims
1. **Held, with M2's correction.** The PR's row is red on the merge base (served `0.39999999976716927`, fresh `0.3999999998835846`, `reused 4 recomputed 0`, keys equal), green on head (`recomputed 1`). The box under the band hides nothing: at ordinary width the fix also works.
2. **Held; no counterexample found.**
   - (a) The verifier reads a side only as `(at, index)` of the rebuild's results (`Witnessing::bodies`, `wire.rs:3175`): the member or output body and its frame, both from the payload of the rebuild's result at `at`. The recorded key is that result's (a family's is over its members), so everything read is under it, at node granularity.
   - (b) `Failed` and `Poisoned` have no key. `wire_clearance` cannot record `None` for a cited pair (N2). A prior `Some` against this run's failed side disagrees and is decided again.
   - (c) The `f64` key hashes slot values at the rebuild's point, so two expressions that agree there build one body.
   - Read only, not built: selection, family-member, pattern and part-instance seats; undo, reorder, rename.
3. **Held.** `lane.witness` is `None` only where the scalar has no clearance lane, the document asserts none, or the node is evaluated in a member's view (`members.rs:374`). In each no pair is ever cited, and main's guard was the same `is_some_and`, so nothing main served is lost.
   - The `(None, None)` arm beside a clearance is unreachable: only `f64` supplies its own nominal results and it has no lane.
   - Cost: the key is the seat's whole node, so a moved sibling output or member decides the clearance again. The rebuild itself runs with `Prior::None` every run (`mod.rs:5413`, `:5438`), so a serve saves the sweep alone.
4. **Held.**
   - The key is computed before the verdict; `Holds` stays served across boxes (existing row green).
   - The `Sym` statement is true: at `Sym<Interval>` the two definitions key apart (`reused 2 recomputed 2`, on base and head). The guard still runs there (that scalar has a lane) and is a second, redundant hold.
   - No third path: the drive's store is made per drive (`drive.rs:1420`) and keys a clearance by its box; the query door has no memo; `Witness` and `Evaluation` have no serde, so there is no stored prior.
5. **Held, with N2 and N3.**
   - `Witness::serialize` and `render` do not print the field; no golden or pin holds a `Witness`'s `Debug` text or a content key (grep over non-Rust files).
   - `pncad::PairOfPoints::of` copies `sides` and drops `rebuilt`, so it does not reach the binding. I did not run the Python suite.
6. **Author's two mutants reproduce; the one-seat mutant is M1.**

   | Mutant | PR construction | PR served row | My rows |
   |---|---|---|---|
   | point alone | red | green | 4 red |
   | never agrees | green | red | green |
   | first seat only | green | green | second-seat and unit's-example red |
   | second seat only | green | green | first-seat red |
   | wire records the keys swapped | green | red | green |
   | wire records the first seat's key twice | green | red | green |
   | wire records the lane's key | green | red | green |
   | wire and guard both use the lane's key | red | green | 3 more red |

7. **The gate.**
   - Hosted, one look: run 47596482519 on b7f7d5e758 was IN PROGRESS. `lint` and `test (app)` running; change filter and merge ref green; the Python suite, interval, demos, tools, viewer/wasm32, STEP export, corrupt input and sym instrument SKIPPED by the filter. There was no step-level result to read and no green to cite.
   - The 18: I ran the named set plus every `clearance` row with the slow set at CI's profile. Head: 110 run, 18 red, the author's 18 by name. Merge base: the same 18 red, plus the four construction rows.
   - Not run by me: the lint steps, the whole of editor-core, other crates.

## Style
Exercised: Q1 (prose and data sweeps over `clearance.rs`, `wire.rs`, the test file), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: the test file and `wire_clearance` end to end, NOT the whole of `eval/mod.rs` (about 8,000 lines).

- **`eval/wire.rs:3145-3149` and `eval/mod.rs:6717-6720`** (Q1, sure). "The rebuild's key at each side" is spelled twice, once by the recorder and once by the guard, and the recorder's comment points at the guard. Two spellings of one rule reconciled by a comment; only the served row keeps them in step.
- **`eval/wire.rs:3101` and `:3145`** (Q7, sure). `let rebuilt` twice in one function for two things: the bodies the verifier reads, then the keys.
- **`clearance.rs:2254`, call at `:1549`** (Q7, likely). `verdict_of` takes `(sides, rebuilt)` as one positional tuple of two arrays. The call site reads `([..], [None, None])` with nothing naming the second.
- **`clearance.rs:428`** (Q5, sure). `ClearanceVerdict::point()` has no caller left anywhere under `crates/` after this diff; its one reader became `clearance_pair`. A public method kept with nothing behind it.
- **`clearance.rs:457-464`** (Q7, likely). A memo's key is now a public field of the report a user reads, and `[Option<ContentKey>; 2]` admits a half-recorded pair nothing produces. I would not have put serving state on the verdict.
- **`eval/mod.rs:6683-6696`** (Q2, likely). Fourteen lines of comment over a seven-line guard, grown from eight. Its last sentence argues the store's safety ("of which the rebuild is a function") at a site that enforces none of it.
- **`eval/mod.rs:6691-6693`, `clearance.rs:425-427`** (Q4, likely). The "cites none, reads nothing of the rebuild" premise (N1). Its sibling verdicts were not swept when the invariant was established: the hold protects only the arm that already knew.
- **Test `an_expression_of_one_enclosure…`** (Q3, sure). Its discriminating assertions are `< s/8` at 1e-10 m, and `half_width` ties the fixture to ε. It can go red, but only at a scale under the tolerance (M2).
- **Test file: `stacked`, `t_box`, the `over` closure** (Q1, sure). `stacked` is `facing_in` again (two unit blocks, a slid copy, a clearance); `t_box` is `gap_box` and `idle_box` a third time; `over` is `eval_over` plus a prior. My rows add a fourth fixture of that shape and are the same finding.
- **Test file header, lines 4-27** (Q5, likely). "What this suite claims, in the order the rows make the claims", numbered 1 to 8, has no claim for any memo-serving row, PR 7512's or these. Class: other suites with numbered headers.
- **Naming** (Q5, unsure). Title "bodies", commit "seats", code "sides", field `rebuilt`, body "result at each seat": several words for one thing.
- **Two rules by lane** (structural-fix check, likely). The cousin was closed in the key at `Sym`; this is closed in a guard at `Interval`. That there are two rules is said in the PR body only, at neither site.
- **Disclosed non-runs** (Q6, sure). Shellcheck, actionlint, other crates, hosted gate: disclosed, none scheduled. Adjacent to the diff, not its subject.

## Rubric
- Idiom and structure: 4. Small, placed where the defect starts; the tuple parameter and the doubled `rebuilt` are the blemishes.
- Test quality: 3. Both rows can fail and both stated mutants bite, but half the guard is unheld (M1) and the signal is sub-tolerance (M2).
- Doc and comment honesty: 3. Two sentences in the body are not what the tree does (N1, N2), and one reason given was never measured (M2).

## Spec deviations
- Reported: the construction is not the unit's example (the reason given is wrong, M2).
- SILENT: `point()` left without a caller; "never served" for an unrecorded side (N2).
- The unit file is untouched; I took that as the tracker's.

## Rows on my branch, each with what it is red under
- `a_gap_redefined_at_an_ordinary_width_is_not_served_the_first_pair_second_seat`: main; point alone; first seat only.
- `a_gap_redefined_at_an_ordinary_width_is_not_served_the_first_pair_first_seat`: main; point alone; second seat only.
- `the_units_own_example_is_not_served_the_first_pair`: main; point alone; first seat only.
- `a_gap_redefined_at_the_symbolic_scalar_is_its_own_verdict`: a key at the symbolic scalar that stops holding its expression (green on main and head).

## Executed and read
- Executed: the six rows on head and merge base; eight planted mutants over them; the 18 named reds plus all `clearance` rows (slow set) on both; the refusal probe on the merge base; fmt, clippy, work lint on my commit.
- Read only: the PR body and diff, unit, PR 7512's body, the store, the drive, the member path, the query door, pncad's and the viewer's readers, the binding, hosted CI's job list.
