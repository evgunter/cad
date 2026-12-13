# Review: read door, PR 8459 at frozen head 2214484da1

## Verdict: NOT-MERGEABLE-AS-IS

The door's enclosure held under every attack I ran (about 330 M member checks, 0 violations). It is not mergeable because its own three slow-set rows are red on the head in every build I made, and the author's account of them does not reproduce. Three gates I could not check in three hours are listed under "not checked".

## MAJOR

**M1. The three node-store rows are red on the head built ALONE; the answer does not differ by build here.** DEMONSTRATED, sure.
- `cargo test -p editor-core --test all` alone, CI profile (opt-level 1): `a_drive_is_the_same_with_its_node_store_on_or_off_…` fails `retrying: the drive has more than one leaf` (line 136) 3 of 3 runs; `every_held_entry_forced_into_a_duplicate_…` fails `bracket: more than one leaf` (line 820) 3 of 3.
- Same head, alone, default dev profile (opt-level 0, separate target dir): both fail the same way, 1 of 1.
- So alone-vs-joint is not the variable on this machine, and neither is opt-level 0 vs 1. The PR body's "built alone, 3 leaves and the rows pass" is the reading that needs re-taking (stale target, another head, or another profile).
- The resolved feature sets of `-p editor-core` and `-p geom-core -p editor-core` are identical for geom-core (`identity-pass-testing, sym-profile-testing, sym-revalue-testing, test-support`), num-traits, libm and interval-transcendentals. The joint build only adds crates (nalgebra, simba, wide, matrixmultiply, approx, num-complex, num-rational, bytemuck, safe_arch) and two `syn` features, so the two selections should link the same editor-core test binary.
- The fixture's own comment already says it: `a_nodes_result_…rs:288`, "at 1e4·ε the read door certifies it whole", above `retrying(1.0e4, tol)`.
- Severity of "an answer that differs by build", had it been real: a D9 break and a blocker whatever its cause. What I see instead is a deterministic premise failure: the door certifies the pad and the 1e4·ε bracket whole, and the rows need a re-cut that still splits. I did not run the third row (`two_drives_are_the_same_…`), and I did not find a second machine state where the rows pass.

## MINOR

1. **The enclosure row passes 5 of 12 unsound mutants.** DEMONSTRATED, sure. `the_first_order_enclosure_holds_every_member` is green under: remainder halved (the author's own), the reciprocal's derivative sign flipped, `atan2`'s ∂/∂x sign flipped, a straddling `select` reading one arm, and the coefficient rounding deviation dropped in `make`. No author row is red under any of them; the reviewer probe is red under all five.
2. **No author row is red where `param_over` leaves the door's memo standing** (mutant R5). DEMONSTRATED, sure. Reviewer row `review_a_moved_bracket_is_read_anew` is.
3. **The intersection with the value is untested.** DEMONSTRATED, sure. Replacing `meet(v, e)` by `e` alone in `read_in` leaves all 15 rows green.
4. **`Sym::<Interval>::enclosure_over_the_box` has no caller and no test**, and `clippy.toml`'s reason sends readers to it. BY-INSPECTION, sure. Its `(Some(Some(e)), true) => meet(value, e)` returns `None` on an empty meet, which its doc reads as "the value is invalid and no member is defined".
5. **An unsettled door answer drops the report's rendered form.** BY-INSPECTION, likely. `decide_sign` returns `read` after `report::record(&read, false, None, …)`, before the `report::active()` branch that renders the blocked node. The same early return turns an Invalid margin into Undecided when `Checked` reads but straddles; that is truthful, but it is a class change the drive sees and the body does not state.
6. **One census reason is false in the letter.** BY-INSPECTION, sure. `SolveScalar::upper`'s `#[expect]` says "it decides no margin"; `mate/solve.rs:443` `on_an_axis` decides a coordinate's sign by `e.upper() < 0.0`. It is sound (a definite value answer, pre-existing code), but it is a decision outside the door behind a reason that says there is none.
7. **`make` declines silently where its two enclosures miss** (`read.rs:458`), the same kernel-bug condition `meet` debug-asserts. BY-INSPECTION, sure. So "empty intersection is debug-asserted" covers one of two sites.
8. **E12 names five reads through the door; the unit builds one.** BY-INSPECTION, likely. E12: "a margin's sign, a value's validity, the choice of a selection's arm, the range a measure reports, and any bracket". Bracket and range are reported and rowed; validity and the select arm (still the value channel's op-by-op read) are not mentioned.

## NOTE
- The author's row asserts the member's point reading ⊆ enclosure, which is stricter than the contract: 0.1 % of my member checks had the point reading poke out by rounding with no violation. The row can go red on a correct door. sure.
- Gate half 1 reads a `#[cfg(test)] #[path]` module file under `sym/` as production (my rows file trips it on my branch), and sees no bracket comparison on `own_number()` inside `sym/` (stated in the script). sure.
- `LaneBox for Dual<T>` is `None`, so `Sym<Dual<Interval>>` over a box decides without the door: a lost read, never a wrong one. sure.

## Claims
1. **Held.** 900,000 random graphs (1–4 parameters, 24 op kinds, shared sub-expressions, widths 0 to 2, scales 1e-12 to 1e9), every node read under the rule the door would use: 14.4 M nodes, 9.9 M `Held` reads, 25,869 `Checked` reads, about 330 M member checks; 0 enclosures disjoint from a member's point enclosure; 0 `Checked` reads with a member undefined beyond rounding.
2. **Held.** By inspection, `Interval::sqrt`/`asin`/`acos` clamp and drop the decoration, so a valid value means no clamp on its path; only `select` prunes, and the door prunes on a sound decision enclosure. By probe: 7.2 M decisions over boxes, 422,215 decided by the door, 0 conflicts with a member's own sign, 0 decided with a member undefined.
3. **Held by inspection, not attacked at the drive.** `meeting` narrows and stays an enclosure; `chosen_point` is a literal; `from_computed` is opaque; `Reading` reads its formula child. Not checked: whether each posed formula is its grouped reading's real at every member, and registered equalities.
4. **Decline held** at `Opaque`/`Free`/`Group` and through `select`/hull (a `None` child is `None`). The ±0.4 opaque mutant was not run.
5. **Memo: held** for a moved bracket (reviewer row). **E6 differential: not taken** (no base build).
6. **Held by inspection**: the door returns the interval's own `sign_within`, `count_decision(false)`. An in-band `Zero` of the value is right at every member, since the real lies in the value.
7. **Not sampled** beyond the 8 census uses (MINOR 6).
8. First-order read and `moves` are pure in (node, brackets) and the axes are sorted: held by inspection. Normal-form method (`plain_form` walks if the memo lacks it, under a 64-term budget): not established. M1 is where a break would show, and I saw none.
9, 10, 11, 12. **Not checked** (time). On 10: the two tilted-cut rows pass on the head here (27.9 s).
13. Read only. `m10_10`'s `m10_9` and `m10_8`'s `a0_alone` shut the door as a tier that had none, and `m10_10` adds an open-door assertion: acceptable. `docm9`'s row now pins "the level drive certifies the seed whole in one leaf", which a door regression turns red. `a_nodes_result_…:288`'s comment is stale and contradicts its fixture.
14. **Judged**: halved remainder is green on the author's rows as reported; that is MINOR 1, not a property of the ten cases only. Wider-enclosure mutant (range never narrower than natural): 4 author rows red, so a door that never decides is caught.
15. Gate ran on the hosted head at step level: lint step 12 "gates" success, `read-door OK … (21 source files scanned)`, the census `--check` line present in step 16. Local `--selftest` green. Clippy plant not run.
16. Five `Real` implementors (`f64`, `Interval`, `Dual<T>`, `Sym<T>`, `Probe`), each with a `LaneBox`; no other in the tree.
17. E12's text on the head already carries "it may settle a read, never leave one unsettled" and "A value that does not move is read on its interval alone", so the body's first "E12 does not say" sentence is E12's own. The `Free` exception and the hull rule are not in E12.
18. No plain `assert!` in `read.rs` non-test code; one `debug_assert!` (`meet`), release declines. MINOR 7.
19. Below.
20. Step level, run 49039482856: every job success except "slow set", step 11, 4 failed of 122: the three node-store rows and `certified_endpoint_census`. `test (kernel)` is green on this head (the brief's red there is gone). Main's census red not re-verified on main.

## End-to-end
The door solves the right problem and its arithmetic is sound as far as I could push it. What is missing in practice is evidence at the drive: the only drive-level rows that exercise it near a threshold are red, and the rows that guard the enclosure are weaker than the claim resting on them.

## Style
Exercised Q1, Q2, Q3, Q5, Q6, Q7, Q8 (`read.rs` end to end). Q4 only for the node-store fixtures.
- `read.rs:412-416` and `:629`: two midpoints in one file, `bracket_mid` in `mid` and `mid_param` at `Param`. The second overflows for a bracket whose ends sum past `f64::MAX`, the defect just fixed in the first; it declines rather than errs. sure.
- `read.rs:147-264`: `Method::Declined` is both a loop arm that never runs and the tally's "unsettled" label. likely.
- `read.rs:828-1007`: 180 lines of instrument (three thread-locals, a global mutex) inside the door's file, with `path`/`door_form`/`last_is_unsettled` forming a small state machine across `scalar.rs`, `sym.rs` and `read.rs`. likely.
- `read.rs:832-835`: two doc comments stacked on `Path`; the first describes `Tally`. sure.
- `read.rs:555,611`: `#[allow(clippy::too_many_lines)]` where the unit elsewhere uses `#[expect]` with a reason. sure.
- `read.rs:518`: `lin(&[(alpha, x)], f0 - alpha * iv(x.c) + e, …)` subtracts `alpha·c` so `lin` can add it back; each pass widens `c` by a rounding. unsure.
- `read.rs:773-791` and `:539-549`: `Min`/`Max` re-spell `between` with a one-sided spread. likely.
- `scalar.rs:276-282`: `own_number` is `value` under a second name so the census does not count it; the gate's blind spot is made by the code it guards. likely.
- `eval/mod.rs:3987`: one `#[expect]` over the whole of `replay_leaf`. unsure.
- `scripts/gates/read-door.sh:54-57`: the door's sites pinned as three source lines verbatim; a reformat is red, a new comparison on `own_number()` is not. likely.

## Rubric
- Idiom and structure: 4. `read.rs` is a clean explicit-stack walk with one predicate; the instrument is tangled into it.
- Test quality: 2. Five unsound mutants and the memo mutant pass every author row; the public enclosure door has none.
- Doc and comment honesty: 3. Module docs match the code; one census reason, one fixture comment and the build-dependence account do not match the tree.

## Spec deviations
- Reported: opaque declines (E12's own text), hull, normal form only on a climbed ask, `LaneBox` a supertrait, ±0.05 not asserted whole, the wider census, the not-run list.
- SILENT: validity and select-arm reads not through the door (MINOR 8); the report path (MINOR 5); the enclosure "travels" as a per-leaf memo with a public reader nothing calls (MINOR 4).

## Executed / read
- Executed: the probe (3 seeds × 300,000 graphs, both rows); 17 mutants, each alone, on geom-core's `sym::read::` rows; `read-door.sh` and `--selftest`; two alone builds of editor-core's `all` (opt 1, opt 0) with the node-store and tilted-cut rows; `cargo tree` feature diff; hosted run jobs, steps and the slow-set and lint logs.
- Read only: `read.rs`, the `sym.rs`/`scalar.rs`/`signed.rs` diff, interval domain ops, E12's passage, the test diffs, the gate.
- Not done: base-tree build and every head-vs-main differential, claims 9–12, the reader-door merge, clippy plants, ε rows.

## Rows pushed
Branch `<rows branch>`, head `<sha>` (cut from 2214484da1; `crates/geom-core/src/sym/read_review_rows.rs`, hooked from `read.rs`; `READ_REVIEW_GRAPHS`/`READ_REVIEW_SEED` set the size, default 300 graphs). The file trips `read-door.sh` half 1 as it stands.
- `review_every_node_of_a_random_graph_encloses_its_members`: red under remainder halved, remainder dropped, clamp under `Checked`, product cross term dropped, derivative at the centre only, reciprocal derivative sign, coefficient deviation dropped, `between` spread halved, `atan2` ∂x sign, `select` straddle one arm, min/max spread halved, centre deviation dropped.
- `review_a_decision_over_the_box_is_every_members`: red under the same, less the coefficient deviation.
- `review_a_moved_bracket_is_read_anew`: red under the memo not cleared in `param_over`, and under the never-narrower mutant.
- `review_the_first_order_enclosure_is_second_order_narrow`: red under the never-narrower mutant (range no tighter than the natural extension).
