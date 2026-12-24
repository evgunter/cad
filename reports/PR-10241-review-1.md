# Review: PR 10241 at c4c5e6ae6

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR, in what the class says of a fit whose bound was never finite. The fix looks local. Everything else is MINOR or NOTE, and the factor's plumbing, the ranking, the cache through a prior and the at-rest check held under what I ran.

Rows: branch `scalar/review-reached-cap-r1`, one commit `e9521bded` on the frozen head, no trailer. One row there is red on purpose (finding 1).

## Findings

**1. MAJOR, DEMONSTRATED. The never-finite fit was narrowing when its cap stopped it, so the clause asks for `Capped`.** (`sure` on the facts, `likely` on the severity.)
- The quarter cylinder at `d = 1e-8`, tolerance 1e-3, read round by round from the real loop:

  | Round | Grid | Cells | Cells with no finite bound |
  |---|---|---|---|
  | 0 to 4 | up to 25 x 17 | 1, 4, 16, 80, 308 | all |
  | 5, the last a factor of 1 admits | 49 x 29 | 1196 | 728 |
  | 6 | 80 x 53 | 3850 | 50 |
  | 7 | 82 x 53 | 3950 | 0, sup 3.5e-8 |

- The loop holds that count: with an infinite sup, `measure`'s marking (`offset_fit.rs:2040-2046`) is exactly the cells with no finite bound, so `report.failing.len()` against `report.cells` is the measure.
- **It answers at a factor of 2, not 8.** `offset_fit.rs:617`, `tests/offset_fit.rs:857`, the row's "Unit 1" and the PR body all say eight. At `d = 1e-9` it is `BoundNotFinite` at 1 and 2 and answers at 4.
- The refusal at 1 says "no refinement of the offset surface's fit could bound its error … Recourse: use an offset distance of larger magnitude" (`offset_fit.rs:945-947`). Two more rounds bound it. `offset_fit.rs:613-616` says "nothing in the loop's state says that more work would have found one", which the count contradicts.
- It carries no token (`expiry`, `offset_fit.rs:1788`, drops `out`). The design's means ask for the token as the payload of a kernel-limit ending.
- In this phase the loop has no stall rule: `Descent::after` counts no round idle before a bound is finite (`descent.rs:113-115`). So the cap is its only stop, and every never-finite refusal at a wall is the cap speaking.
- `SeedOverCap` is `Capped` because "a fit that never started has not stopped narrowing". The same sentence fits this case, and it is classed the other way.
- Why MAJOR: `Descent` tracks one scalar, and that is the shape seven units build on. A search with a second measure of progress reads as "the limit" under it.
- Reproduce: `cargo test -p geom-brep --lib reached_cap_r1` (green, pins the counts); `cargo test -p geom-brep --test all reached_cap_r1` (`a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit` is RED at the head).

**2. MINOR, BY-INSPECTION. A build of record still hands a refusal across factors where the refusal claims no cap.** (`likely`)
- `RecordBinding::of` (`eval/mod.rs:5643-5654`) refuses a record only where a node's refusal is `capped()` at a smaller factor. The record stores no allowance.
- A node refused `IdleAtWall` or `BoundNotFinite` at 1 is `RecordRefused` in a dual run at 8, which the run itself might answer (finding 1's fit does at 2).
- The drive's store compares the whole allowance (`eval/mod.rs:5397`), so one invariant has two rules.
- Not demonstrated: the PR's loft shelled at 4e-8 to 4e-6 of its scale fits every wall at 1, and I found no document that refuses either way.

**3. MINOR, DEMONSTRATED. Python: `work_factor=True` is accepted, and the refusals name neither the argument nor the rule.** (`sure`)

  | Value | Result |
  |---|---|
  | `True` | accepted, as 1 |
  | `False`, `0` | `ValueError: invalid zero value` |
  | `-1`, `2**32` | `OverflowError: out of range integral type conversion attempted` |
  | `1.5`, `2.0` | `TypeError: 'float' object cannot be interpreted as an integer` |
  | `2**32 - 1` | accepted |

- The stub says only that 0 raises `ValueError`. `test_work_factor.py:103-110` pins the `OverflowError` for -1 and has no bool row.

**4. MINOR, DEMONSTRATED (mutant). A nested ladder may flatten a cap to a limit and no row sees it.** (`sure`)
- `Evidence::into_rung` (`ladder.rs:1211`) with `Ranked::Capped(e) => Rung::Blocked(e)` leaves all 22 `ladder::` rows green. One caller: `topo/src/boolean/vtxfac.rs:3570`.

**5. NOTE, BY-INSPECTION. Catch-alls and flattenings on the way up, none reachable today.** (`sure` they exist)
- `ShellError::capped` ends `_ => None` (`shell.rs:706`), and so does `NodeErrorKind::capped` (`eval/mod.rs:3755`). The next variant or operation that fits is silently no cap.
- The PR's sweep covered `Refusal` and `Ending`. `Ranked` was not in it:
  - `Ranked::Capped` filed with `Blocked` at `boolean/join.rs:5498`, `boolean/shell_witness.rs:262`, `solid_contain.rs:5198`;
  - with `Unsettled` at `stands.rs:841`.
- `link.rs:1882` turns `Refusal::Capped` into an abort. `link.rs:1019` and `chord_join.rs:6299` file it with a limit.
- No tracker file carries these for unit 6; only the PR body does.

**6. NOTE. For the units after: a kept `Rung::Capped` with a later rung answering.** (`likely`)
- At a larger factor the capped rung may answer first. The index `at` and the spliced runs then differ by factor, so the decision log is not the same bits.
- No ladder keeps a capped rung today.

**7. NOTE, DEMONSTRATED. The lever at `u32::MAX` reads "a work factor above 4294967295"**, which no call can state (row). Neither door bounds the factor: at 2^32 - 1 the fit's only stops are a stall and memory. (`sure`)

**8. NOTE, DEMONSTRATED. The stub's retry loop, run as written on the PR's own document**, on an opt-1 wheel:
- capped at 1 (2 s), capped at 2 (6 s), then at 4 the walls fit and the shell refuses after 530 s: "the kernel cannot yet measure a face of this kind".
- The loop stops. Today the lever cannot reach a value from the document door on any known document. The PR discloses this, and `work/shell/a-shelled-loft-stops-at-a-section-of-its-fitted-walls.md` files it.

**9. NOTE, DEMONSTRATED. A bound lower by one rounding counts as narrowing.** Quarter cylinder, `d = 0.1`: round 2 is below round 1 by 2e-17 m, so it is not idle and a cap there would be `Capped`. Cost: one wasted doubling. (`sure`)

## Claims

| # | Result | Evidence |
|---|---|---|
| 1 | Held | Only `samples.limit()` and `work.admits` read the factor (`offset_fit.rs:1239`, `1288-1291`); the stall is asked before the wall. `a_larger_factor_moves_no_fit`, the scripted row and the prior's reuse row pass. `sweep`'s rows not run. |
| 2 | Held, with finding 9 | First round and just-finite claim a cap, by the module's "falling from +∞". Equal, NaN and +∞ are idle. A widened marking is not idle. No row asserts `[∞, 1.0]` claims. |
| 3 | Doubt confirmed, as the author says | Row: a `Capped` from a one-round `Descent` and a token with `spent > allowed`; `not_begun` needs no `Descent`; `Allowed::ran_out` is public. `work.rs:14` ("only a loop with a stall rule can make") says more than the types hold. `ladder.rs:177` and the README state a rule. |
| 3, a shape | None closes it at a fair price | Cheap partial: `Descent::stop` hands back the wall already classified, so the stall is asked first by type. A one-round `Descent` still forges. |
| 4 | Held | Real 49 x 49 seed: `SeedOverCap` at 1, runs at 2 (row). The refusal names no admitting factor. `ReachedCap` has `spent = 0` and not the grid, so a script doubles. |
| 5, `IdleAtWall` | Not settled on a real fit | About 125 real fits pushed to the cap (saddles, cylinders, sphere bands, bumpy, 80 drawn biquadratics): all `WallReached`. The words are accurate. The class follows the clause. |
| 5, `BoundNotFinite` | Settled: the clause asks for `Capped` | Finding 1. |
| 6 | Held for a prior, a drive's store, a part; not for a record | Prior serves `value()` and members only (`eval/mod.rs:6970-6984`). A faulted part row is not carried. No memo in `topo` keeps a fit's refusal. Record: finding 2. |
| 6, the store | A mismatch drops the whole store, but no production path makes one | Seat and leaves come from one `leaf_options` (`drive.rs:1676`, `2074`). Only the test door `testing::Store::serve` mismatches. |
| 7 | Partly | Finding 5. `classify_offset_fit`, `ReplaceFaceError::refusal` and the Python class carry it. |
| 8 | Held | Mutant "limit ahead" reddens `a_cap_reached_ranks_first…`. A doubling loop ends when the fit answers, stalls or the factor overflows; the stub bounds it at 64. `NotFinished::refusal` ranks the other way and says why. |
| 9 | Held | `limit()` saturates; nothing is sized by it. Wrapping mutant reddens. |
| 10 | Partly | `WorkAllowance::factor()` has one reader, `eval/mod.rs:5650`. A pool would also meet `Capped.factor`, `RanOut::factor`, `Copy`, `Eq` (`eval/mod.rs:5397`) and `const ONE` in about 170 files. |
| 11 | Held by inspection | Same constants under `Allowed::fixed` in `ssi/certify.rs:1202`, `2037` and `props/quad/run.rs:427`. Not run. |
| 12 | Held | `recertify` measures the stored fit. The row passes and pins the derive path (the slot is forged at 2ε to force it); a face minted in production is read. |
| 13 | Held at 4; finding 7 at the top | Unit row asserts "above 4". Python text read at 1 and 2. The viewer is untouched and shows the sentence with no control (filed). |
| 14 | Falsified in part | Finding 3. Fields match the stub. The loop runs and stops (finding 8). |
| 15 | Held, but for "eight times" | DESIGN changed in the *Not yet* alone. README table, GUIDE and QUAD-MEASURE-SPEC agree with the code. |
| 16 | Reproduced in `geom-core` only | Red: `capped` without idle, `capped` without finite, limit ranked ahead, wrapping product. Green: finding 4. The PR's `geom-brep`, `topo` and `editor-core` mutants not re-run. |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only around the touched functions.

- **(matters most) Q1. Two rules for one invariant.** The store compares allowances for inequality (`eval/mod.rs:5397`); the record compares factors of capped refusals with `<` (`eval/mod.rs:5650`). The record's rule is a proxy for an allowance it does not store. `sure`
- **(matters most) Q2. "What stays a rule for whoever writes a loop"** (`descent.rs:185-190`) is an invariant nothing enforces. The tree breaks it outside any loop five times: `ladder.rs:2190`, `offset_fit.rs:3660`, `validate.rs:21685`, `test_support_samples.rs:1289`, `tests/budget_faces.rs:295`. All are tests or samples, but they are the pattern the next loop copies. `sure`
- **(matters most) Q5. `work.rs:1` says "The one counter of allowed work".** `bisect::Budget`, the clearance pair budgets and `member_budget` stand beside it. The PR says so; the header does not. `sure`
- Q1. Four hand-written `capped()` forwards (`OffsetFitError`, `ReplaceFaceError`, `ShellError`, `NodeErrorKind`), built three ways: an exhaustive match, through `refusal()`, and two with catch-alls. `sure`
- Q1. `Kind`, `Ranked`, `Rung`'s kept arms and `Evidence`'s fields are four parallel lists of one set. `likely`
- Q1. `WorkAllowance::times(NonZeroU32::new(f).unwrap())` is written as a local `times` in eight test files. `sure`
- Q5. The three fixed counters name caps nobody reads ("quadrature_work", "ssi_hull_work", "cover_work"): those loops never call `ran_out`. `sure`
- Q5. `RanOut.spent` means the last grid's samples for the sample cap and every grid's for the work cap (`offset_fit.rs:1289`, `1291`). Python's "how much the search used" covers both loosely. `likely`
- Q4. `validate.rs:4281` says "the check ran out of allowed work … allow more work" on an arm that the same comment says is never raised at rest, at a door that takes no factor. `sure`
- Q3. `a_store_of_another_work_allowance_is_not_read` pins a comparison through a test-only door at default options; no production path can make the mismatch. `likely`
- Q3. `a_face_fitted_at_a_larger_factor_is_certified_with_none` compares the `Debug` of two different bodies' error lists; they are equal only if both are empty, which the next assertion already says. `likely`
- Q6. "Whether the words should cover it is a question for the row" (PR body, on `BoundNotFinite`): the row records it as decided, so the question is scheduled nowhere. `sure`
- Q6. The sweep's disclosed blind spot (`matches!`, `_`) has no follow-up; finding 5 is what it missed. `sure`
- Q7. `Descent::<()>::not_begun(out)` is an associated function on a generic type that reads no descent. `sure`
- Q7. `Capped` stores cap, factor and spent and rebuilds a `RanOut` (`descent.rs:217-221`); it is a `RanOut` whose factor is `Some`. `likely`
- Q7. `WallReached` and `IdleAtWall` share five fields and differ by one bit. `unsure`
- Q2. The `BoundNotFinite` doc (`offset_fit.rs:608-625`) argues at length for a class that the measurement contradicts. `sure`

## What I executed

- **Build** of the frozen head at opt 1 (the test job's configuration), target outside the checkout.
- **`geom-brep`:** `scripted_rounds` and `recourse_tests` (all pass); 27 `offset_fit::` rows of `tests/all` (all pass); my rows.
- **`topo`:** `offset_fit_door_rows`, `standing_tests` (31 pass).
- **`editor-core`:** the two rows of `a_capped_node_is_asked_again` and the store row (pass); a thin-shell probe, not kept.
- **Python:** a wheel of the head; the three `test_work_factor` rows (pass); the door probe; the stub's loop.
- **Mutants:** five in `geom-core`, in a second tree.
- **Gates:** `payload-rung-sweep.py --check` and `work.py lint`, clean.

Not executed: `sweep`'s rows and any shell that builds; the full suites; other ε; clippy; `run-gates.sh`; the PR's mutants outside `geom-core`; a 32-bit target. The first build was killed for memory on `topo`'s test binary and re-run with fewer jobs.

## Deviations

- **The at-rest row is in `topo`, not from the document door** (disclosed): better than nothing possible today, and filed.
- **`BoundNotFinite` is not `Capped`** (disclosed as a cost): finding 1; owes the fix, not a follow-up.
- **`bisect::Budget` stays; the test doors run at 1; the viewer has no control** (disclosed): each scheduled or filed.
- **The sites that file `Capped` with a limit or an abort** (disclosed in the PR body only): owe a line in the row for unit 6.
- **Silent:** the "eight times" figure is a measurement at 8 reported as the threshold.

## Corrections to the brief

- Claim 14 expects a clear error for a bool: there is none, it is accepted.
- Claim 5's doubt cites eight times the caps: twice is enough.
- Claim 7 names `Rung`; the PR's sweep and its body cover `Refusal` and `Ending` only.
