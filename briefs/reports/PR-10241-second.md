# Review of PR 10241, second reading, head `3f5c0b52547` (base `76b0517c73e`)

Rows: branch `scalar/review-reached-cap-r2`, commit `e09b3918993`, no trailers. Two rows there are red on the head on purpose (findings 1 and 2), one is green (finding 3).

## Verdict: APPROVE-WITH-FIXES

One MAJOR. A shell inside a repetition says "allow more work", but `NodeErrorKind::capped()` answers `None` for it, so the documented retry never runs. The fix is local. The class, the token, the factor and the fit's classification survived everything I ran against them.

## Findings

**1. MAJOR · sure · DEMONSTRATED. A family hides its member's reached cap.**
`crates/editor-core/src/eval/mod.rs:3809` lists `MemberRefused { .. }` in the `None` arm of `capped`. `carried()` (`:3865`) has no arm for it either, so `carried_chain` never gets to its `source`. `eval/members.rs:438` wraps every member's refusal in it. A shell whose thickness or operand reads an index therefore refuses as `MemberRefused { source: Shell(..) }`, with `source.capped()` `Some` and `kind.capped()` `None`.
- The refusal's text carries the member's own recourse, which asks for a larger factor.
- Python's `EvaluationError.capped` reads the same function (`pncad-py/src/py/value.rs:67`), so by inspection it is `None` there. The retry loop printed in `pncad.pyi` (about `:262`) then re-raises at factor 1.
- The function's doc says that `None` means "more work is not what it lacks", which is false here.
- The viewer already looks through `source` (`nodes.rs:2748`, `recourse.rs:720`).

Reproduce: `cargo test -p editor-core --test all -- a_family_whose_member_reached_a_cap_says_so`. It fails at its last assertion, "the family hides its member's cap"; the assertion before it, on the source, passes.

**2. MINOR · sure of the mechanism, likely on the severity · DEMONSTRATED. A refusal inside a part crosses a factor through a carried part row.**
`PartStore::enter` (`eval/parts.rs:959`) serves a prior's part row at any allowance. The row holds the part's refused nodes as well as its product. Where the product does not read the refused node, the row is good and is carried.
- My row: a part with a capped shell and an unrelated block as its product. A run at 1 stands, and a dual at 2 over it is `RecordMispaired(Options)`, as intended.
- A run at 2 with that run as its prior evaluates no part (`part_evaluations` is 0). It holds the refusals made at 1 in an evaluation whose allowance is 2. A dual at 2 then binds to it.
- This contradicts the doc of `EvalOptions::allowance` ("a node it refused is asked again under this run's allowance") and the PR body ("An evaluation used as a prior serves no refusal").
- I found no wrong value: the product does not read the node. The harm is that a reader of the part's own nodes, and the record's pairing, are told the wrong factor.

Reproduce: `… -- a_parts_refused_node_is_asked_again_at_a_larger_factor`.

**3. NOTE · sure · DEMONSTRATED. An `IdleAtWall` at 1 that answers at 2 (claim 5).**
A ruled patch with a twist of 0.2, at x = 1e6, `d = -0.05`, tolerance 1.07e-9. At 1 it is `IdleAtWall` after round 8 (best bound 1.0835e-9). At 2 one more round reaches 1.0660e-9 and it fits. The classification follows the clause ("a search that cannot tell the two apart says this one"), and the words are true. The advice is only to loosen the tolerance, and `capped` is `None`, so nothing leads the user to the factor that works. The PR body states this cost for `BoundNotFinite` and not for `IdleAtWall`. Green row: `reached_cap_review_two::a_fit_idle_at_its_cap_can_answer_at_a_larger_factor`.

**4. MINOR · sure · BY-INSPECTION. `BindingViolation::Options` says something false.**
`crates/editor-core/src/stackup.rs:331` and `:388` say "or less allowed work, which it ran out of". The head refuses a record made at any different factor, larger ones included, and one that refused anything, for whatever reason. The PR's own row covers both. This was true before repair 2 and was not moved with it. `RecordMispairing::Options` has the right text.

**5. MINOR · likely · BY-INSPECTION. The other Python doors that evaluate take no factor.**
`solve_document`, `constrain`, `place_mated`, `draw_on_face`, `take_over`, `corner_frame`, `remove_mate` (`pncad-py/src/py/doc.rs:1355, 1393, 1830, 1941, 2097, 2145`; `mate.rs:1123`) and the range search (`range.rs:883`, `stop_of`) build default options, so they run at 1. Where such a run reads a capped shell, the user has no lever at that door. The same lack in the viewer is filed. For Python I found it neither in `work/` nor in the PR body. I did not build a document that shows the refusal coming out of one of these doors.

**6. NOTE · likely · BY-INSPECTION. `Reach` and `Descent` take unguarded values.**
Both are public (`geom-core/src/descent.rs`, `past` at `:111`). A first `Reach::Bounded(NaN)` stays the furthest for good, since nothing compares below it. The offset fit is safe, because it only says `Bounded` where no cell is open. The seven later units are the ones that could trip on it: `From<f64>` guards, and the constructors do not.

**7. NOTE · sure · BY-INSPECTION. A whole store, and a whole record, is lost over one refusal.**
A drive's store at another factor is refused whole, values included, and a record that refused one node anywhere mispairs every node of the dual. That is correct but costs work, so "an answer crosses any" holds for a prior evaluation and not for these two. The PR body says so.

## Claims

1. **Held**, partly by inspection. Only the two `limit()` reads in the fit's loop use the allowance, and each decides "another round or refuse". Over 24 fits at factors 1, 2 and 4, the reached bound never rose with the factor. `the_factor_multiplies_both_caps_and_moves_no_answer` passes. I did not run the bit-identity rows (`a_larger_factor_moves_no_fit`, and `sweep`'s).
2. **Held**, with the disclosed edge. The share is exactly 1 until a cell closes, and any share ranks behind any bound. With nothing newly closed it can still fall by one rounding, since the same open area is summed over a finer cutting. That claims a cap once too often, which the doc states. A NaN share fails to the limit.
3. **The doubt stands, and I found no cheap shape that closes it.** `Capped::of` is now `pub(crate)`, and the public ways in are `Descent::ended` and `not_begun`, so a one-round `Descent` made on the spot still works. The type's doc says so. The README's "which alone can say that a cap was reached" (`crates/geom-core/README.md:27`) still says a little more than the types hold.
4. **Held.** The seed row shows a refusal at 1 and a run at 2. A seed admitted by the sample cap is always within the work budget (2304k against 16384k).
5. **Answered**: finding 3 gives the fit you asked for. `BoundNotFinite` is true of both cases and carries its token. The 1 × 5 quarter cylinder at `d = 5e-9` also goes from `BoundNotFinite` at 1 to `OpenAtWall` at 2, so the `1e-9` case is not a lone one.
6. **Falsified in one place** (finding 2). It holds through `prior` for the document's own nodes, through a drive's store and through a build of record. The rule is one function, asked by the store and the record; the part row asks nobody. I read the clearance and product memos and found no refusal kept across factors there.
7. **Falsified in one place** (finding 1). `NodeErrorKind::capped` has no catch-all; the arm itself is wrong.
8. **Held** by inspection. A doubling loop stops: the factor is a `u32`, and Python raises `ValueError` past it. A limit beside a cap can cost up to 32 useless retries, and cannot loop forever. In my fits a retry also ended on its own, as `WallReached` at 1 and `IdleAtWall` at 2.
9. **Held** by inspection and `a_factor_past_the_counters_integer_saturates`. Nothing is sized by the limit. Not run on 32 bits.
10. **Held as far as it goes**, by inspection. The factor is read by `Capped`, the refusal's words, Python's `ReachedCap` and tests; no question reads it to decide. A pool would survive the callers' signatures, but not these words or `ReachedCap.work_factor`, which name a factor.
11. **Held** by inspection: the other loops use `Allowed::fixed` at the same sizes. "`Descent` moved unchanged" is not literally so, since `after` now takes a `Reach`; a loop that hands a bound alone reads the same.
12. **Held** by inspection only. Tier 3 recertifies the stored fit and runs no loop. **I did not run its row**: see below.
13. **Held** by inspection for a node that stands alone; finding 1 is the exception for scripts. The lever prints the factor in force, so at 4 it reads "above 4". At the largest factor it asks for a larger one still, which the PR discloses.
14. **By inspection held, not executed.** The checks and the stub agree with the claim. The retry loop fails for a family (finding 1).
15. **Held**, apart from finding 4 and the texts under Style. DESIGN's diff is the *Not yet* alone. **The PR body matches the head** where I compared them.
16. **Held for the mutants I tried**, below.

## Repairs

1. **Holds.** The `1e-8` cylinder is `OpenAtWall` (728 of 1196) at 1, and its retry row passes.
2. **Holds** for the document's own nodes and for a record's parts; a prior's part row is the gap (finding 2).
3. **Holds** by reading. Not executed.
4. **Holds** by the row `evidence_is_one_rung_of_its_ranked_kind`, which passes and goes red under my ranking mutant. I did not mutate `into_rung` itself.
5. **Holds in form, not in substance**: no catch-all, but the arm in finding 1 is wrong. The other three parts hold.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. The first two matter most.

- **Q4 / Q5 · sure.** The fit's docs count its endings by hand in four places, and they have drifted. `offset_fit.rs:416` says eight ways and `:468` six faces. The `# Errors` section of `fit_offset_at` (about `:1228`) says "five terminations" and leaves out `OpenAtWall`. The doc of `OFFSET_FIT_SAMPLE_CAP` (`:285–290`) names neither `OpenAtWall` nor `IdleAtWall`, and sends every wall stop with a non-finite bound to `BoundNotFinite`, which is no longer so. The class is a prose list that restates an enum.
- **Q1 · sure.** "Which refusals wrap another" is known in several places: `carried()`, `capped()`, and the viewer's two walks through `source`. They disagree about `MemberRefused`. An exhaustive match makes an author visit each arm, but does not tell them that an arm holds another refusal. Finding 1 is that class, and the next standing read off a kind will meet it again.
- **Q2 · likely.** The enum doc of `OffsetFitError` and the docs of `Reach`, `Descent` and `Capped` are longer than the code they defend, and the same argument (what a cap claims, and when) is told in `work.rs`, `descent.rs`, `ladder.rs` and `offset_fit.rs`. That is how the drift above came in.
- **Q5 · likely.** `WorkAllowance`'s doc (`work.rs:31`) says a question "reads no number", while `factor()` is public at `:57`. Nothing but the sentence stops a later unit from reading it to decide.
- **Q3 · sure.** `NodeErrorKind::capped` was pinned only on a shell that stands alone, so its wrapped cases could not go red. The 70-odd arms of its `None` list give the look of a sweep that no test backs.
- **Q6 · likely.** Finding 5 is a narrowing that is neither disclosed nor scheduled.
- **Q2 · unsure.** In `NodeErrorKind::capped`, `NotFinished` answers `None`, though `NotFinished::refusal` can now hand on a capped finding. I believe that is unreachable today, since checks at rest take no factor. Unit 6 would make it reachable, and it would be silent.

## What I executed

Built at opt 1, ε 1e-9.
- **The PR's rows, all green:** `work`, `descent` and `ladder` in `geom-core` (31); the unit rows of `offset_fit` with the scripted and traced rounds in `geom-brep` (33); `a_cap_reached`, `offset_fit::a_fit_with…` and `offset_fit::a_retry…` (5); in `editor-core`, both rows of `a_capped_node_is_asked_again` and `a_store_of_another_work_allowance_is_not_read`.
- **Probe:** 24 fits (quarter cylinders, sphere band, bumpy patch, saddles near and far) at factors 1, 2 and 4, at a tolerance nothing can meet, reading where each stops.
- **Mutants, my own.** Every one reddens something:

| Mutant | Red rows |
|---|---|
| a cap claimed whether or not the last round narrowed | 1 in `geom-core`, 3 in `geom-brep` |
| a kept limit ranked ahead of a cap | 2 ladder rows |
| the open share counts cells | the traced row |
| the open share falls whenever cells are cut finer | the traced row |
| refusals hold at any factor | the record's row and the store's row |
| refusals hold at a larger factor | the record's row |
| the store forgets its factor | the store's row |
| refusals inside parts not looked for | `a_node_the_record_refused_inside_a_part_…` |

The count mutant is caught by one row only, the traced fit; the scripted row on area tests the marking and not `measure`.

**Not executed:**
- `topo`'s `a_face_fitted_at_a_larger_factor_is_certified_with_none`. The first build of the `topo` unit tests was killed for memory, and I stopped the second one unfinished. Running that row would settle claim 12.
- The Python suite, `sweep`, `viewer`, `verbs`, clippy, the gates, and any suite in full.
- After my two `editor-core` rows ran, I removed a print and a comment from them and ran rustfmt, and did not compile them again. The `geom-brep` row was run as committed.

I ran past your hour and a half, mostly on builds.

## Deviations

- **The open share is of area and not of cells** (disclosed): better than a count; the mutant shows the difference on a real fit.
- **`SeedOverCap` is `Capped`** (disclosed): agrees with the clause.
- **No document capped at 1 that has a value at a larger factor** (disclosed): filed under `work/shell`, so scheduled.
- **The viewer has no control** (disclosed): filed.
- **At the largest factor the recourse asks for a larger one** (disclosed): on the row; harmless.
- **`IdleAtWall` refuses fits that a larger factor answers** (silent for this face, finding 3): follows the clause, and owes a sentence where the PR states what the class costs.
- **Python's other doors run at 1** (silent, finding 5): owes a scheduled follow-up.
