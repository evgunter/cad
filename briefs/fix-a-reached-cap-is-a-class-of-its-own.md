# Fix brief: PR 10241, a reached cap is a class of its own

The first review of `c4c5e6ae6b4` is in: **not mergeable as it is**, one MAJOR, three MINOR, five NOTE. The factor's plumbing, the ranking, the caches through a prior, the counters and the at-rest check held. The reviewer's rows are on `scalar/review-reached-cap-r1` @ `e9521bdedd6`: take them. One is red on this head on purpose (`a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit`).

The hold on your branch is lifted. After this pass a **second reviewer reads the whole unit** on the head you freeze, so leave it as you would for a first reading.

## 1. A fit with no finite bound yet can still be narrowing (MAJOR, demonstrated)

The reviewer found what you measured: at `d = 1e-8` the last round before the cap takes the cells with no finite bound from all of them to 728 of 1,196. The question was still narrowing, and the clause asks for `Capped` there. The loop holds that count already.

It is MAJOR for what comes after: `Descent` knows one measure, a finite bound, and seven units build on it. A search whose first measure is not finite reads as "the limit" under it.

**What it has to say**, the form yours:

- The progress of a round is **the share of the question with no bound yet, and then the bound**: a finite bound is below any share, and a smaller share below a larger one. The last round narrowed the question where it went below the lowest reached. `capped` asks that and nothing else.
- **The stall keeps reading finite bounds alone**, as it does: no fit that answers today may move, and your count of two idle rounds at 1 and 2 shows that it would.
- **The share is of the chart's area** (corrected 2026-12-24 00:33Z; it said counts of cells, compared exactly). A count is no measure of the question: a closed cell whose column one open cell marks and whose row another marks is split into four, while each open cell is split into two, so the share of cells can fall with nothing closed (the author's example: 1/2, then 4/9). "Every cell open" is decided by the count, and is exactly 1. Otherwise the share is one number, compared as a bound is.
- A loop whose measure is finite from its first round hands no share.

**What stays the limit**: `d = 1e-9` at a factor of 1 and `1e-12` at any. No cell had closed when the work ran out, the search cannot tell the two apart, and the clause then says the limit. `1e-9` would answer at 4, and that is a cost to state in the body and on the row. Do not reach for a finer signal.

**But that refusal has to be true and has to carry its token.** Today it says "no refinement … could bound its error" and sends the caller to a larger distance. Neither is known. It says what happened: the allowed work ran out before any part of the fit had a bound, on this grid. The recourse may name the distance; it may not say that more work would not help. And the token rides in it, as in `IdleAtWall`, since the design asks that of every ending at a spent bound that is no reached cap. `BoundNotFinite`'s doc and the module's second bullet are rewritten with it.

"Eight times" becomes what you both measured, a factor of 2 for `1e-8` and 4 for `1e-9`, in the doc, the row, the test and the body. The row's "whether the words should cover it" is answered by this section.

## 2. A refusal crosses no factor; an answer crosses any (MINOR, taken)

`RecordBinding::of` refuses a record only where a refusal in it is `capped()` at a smaller factor, while the store compares allowances. A node refused as the limit at 1 may answer at 4 (section 1). One rule for both, in one function: what was refused at one allowance is served to no run at another, and what was answered is served to all. The record keeps the allowance that it refused at, as the prior does. A row at the record's door, if a document that refuses can be made; otherwise at the function.

## 3. Python's `work_factor` (MINOR, demonstrated)

`True` is accepted as 1, and a value out of range names neither the argument nor the rule. A `bool` is refused, and every refusal says `work_factor` and what it may be. The stub says which exception for which. The row that pins `OverflowError` for −1 follows.

## 4. A nested ladder may flatten a cap and no row sees it (MINOR, demonstrated)

`Evidence::into_rung` with `Ranked::Capped(e) => Rung::Blocked(e)` leaves all 22 ladder rows green. A row.

## 5. Smaller, taken

- **Catch-alls** in `ShellError::capped` and `NodeErrorKind::capped`: exhaustive, so that the next variant is a compile error.
- **On the row, under unit 6**: the places that file `Ranked::Capped` or `Refusal::Capped` with a limit or an abort (the review's finding 5 names nine), that your sweep did not cover `Ranked`, and finding 6 (a kept `Rung::Capped` with a later rung answering gives a log that differs by factor).
- **At `u32::MAX` there is no larger factor**, so the lever is a sentence that no call can follow. If `RanOut::factor` can answer `None` there in a line, do that; otherwise leave it.
- **The five one-round `Descent`s in tests and samples** (`ladder.rs:2190`, `offset_fit.rs:3660`, `validate.rs:21685`, `test_support_samples.rs:1289`, `tests/budget_faces.rs:295`): one door in `test_support` that hands out a sample `Capped`, under a name that no loop would copy. The same for the `times` helper that eight test files write.
- **Headers that say more than holds**: `work.rs:1` ("the one counter") and `work.rs:14` ("only a loop with a stall rule can make"); `RanOut::spent`'s two meanings; `validate.rs:4281`, which offers more work at a door that takes no factor.
- **`Descent::stop` hands back the wall already classified**, if that is a small change: then the stall is asked before the cap by type, and a rule for the writer of a loop goes. `not_begun` reads no descent: it belongs on `Capped`.
- `a_face_fitted_at_a_larger_factor_is_certified_with_none` compares two `Debug` strings that are equal only where both are empty: the assertion after it says so already.

## Not taken

- A bound lower by one rounding counts as narrowing (finding 9): one doubling at most. A sentence where `capped` is defined.
- The fixed counters' names that nobody reads yet, `WallReached` beside `IdleAtWall`, and the four parallel lists in `ladder.rs`: units 2 to 8 touch them.
- A bound on the factor.

## Then

- **Main, once**, at a point that suits you: CIW's #9946, #10061 and #10065 are in (a box's ends come from `ends()`; a decision's name is a variant of its door family's enum).
- The full list on the merged head, three ε for what reads one, the source-text rows (`every_decided_name_is_read` stops at its first finding, so read it again once main's is gone), `sweep`'s saddle rows, the Python suite, and the mutants of sections 1, 2 and 4.
- The body: what the class says of each ending in one table, the costs of section 1, and what ran on which head. It names no reviewer and no model.
- Freeze, and report the head.
