# PR 8033 — delta re-review at `e9e285cdbf1461026eb3b0278fa0982b249eb377` (your review was of the frozen head `ffec9dcd479b`)

Two reviewers read the frozen head on one brief, apart. One MAJOR was raised, so the tier owes a delta by both on the fix pass's head, and this brief is the same for both. The fix pass answered one list of twenty items, the adjudicated union of the two reviews, which did not say whose each was: `briefs/PR-8033-fix-list.md` on this branch (`tesslane/review-brief-ruled`). Some items are yours and some you have not seen. You still work alone: read no branch under `analysis/`, and of PR 8033 only its description and check runs (never its comment thread; no other PR's thread). Commit, push and post nothing; report to the orchestrator in one message (or numbered parts); your report names no model. Everything below that the fix pass "says it did" is the implementer's claim: verify, do not trust. Your container may have been rebuilt: both reviewers' probe sources are in `briefs/PR-8033-reviewer-probes/` on this branch; say in the report what you had to rebuild.

**The delta.** `git fetch origin tesslane/projected-spline-trims main && git checkout --detach e9e285cdbf1461026eb3b0278fa0982b249eb377`. This head holds main at `1a07effb9fa` (merged in `6d076ca9064` and `a26df9cfeb3`, before the fix pass), and that is the base for every differential: the unit alone is `git diff 1a07effb9fa e9e285cdbf14 -- crates demos .config work` (34 files, +1,713 −354). First-parent since your head, oldest first:

- `6d076ca9064`, `a26df9cfeb3` merges of main; teapot wall 3's mesh pin retires with wall 2's; the ε 1e-12 line fixture's cure
- `18992f40ded` tracker
- `ec1e2e9a588` **the bound reads the net restricted to each part; `geom` pairs pieces to spans once; the rows rewritten** (items 2 to 6, 8 to 10, 14, 17, 18)
- `4c4960d16c7` items 1, 7, 11, 15, 16; `ThroughPole`'s doc
- `8354ec8bd38`, `e4af793ee76` tracker
- `101d30db473` the rows' *Breaks if* trued against the mutant table; the search row in the slow set
- `466f3acebe8` the sampler's callers state the period
- `385c8242b98` item 7 (rows at every ε, timed), docs
- `8ca6a0e4cd4` a restricted control with an uncertified bound refuses; the census roster line
- `e9e285cdbf1` the span-overlap comparison by `partial_cmp`

Main has moved about 290 commits past `1a07effb9fa`. The implementer merges it on top of this head now. **That merge is NOT part of this brief**; it comes to you afterwards as a short addendum. Review `e9e285cdbf14` against the main it holds.

## What changed in kind

**The lever is no longer read off a knot span's `p + 1` controls.** Item 6 (a coarse net refuses with a false type: the one-span rational quarter of a parallel read `ThroughPole` on the equator) was measured before it was built, and the orchestrator ruled the build: `net_stretches` cuts the asked span at the net's knots AND at the image's own piece breaks, and each part reads its knot span's `sup|C′|` over the lever of the box of the net RESTRICTED to that part (`projected::piece_controls` at `Interval`). The window box is gone, and with it the two window-one-off mutants. The implementer says, and the PR body repeats: 24,480 asks, none under the true speed, 22,725 answered against the window's 20,614; the quarter parallel answers at three ε (azimuth 2.343 where the image moves at 1.657); the corpus's bounds 0.991 to 1.000 of the window's and every triangle count the same in 60 cells; 22.8 ms an ask against 18.5. **Not proved, by its own account**: that a part's restricted box inherits the mint's sector condition, so the refusal arm for a part that still reaches the singular set is kept.

## Claims to falsify

1. **The restricted bound is sound.** Each part's restricted controls enclose the curve on that part, so the quotient holds there, at `Interval`. Turn your probe on it: parts of no width, asks that end on a knot or on a piece break, nets whose piece breaks are not knots, repeated knots, rational weights near the limits, degree 1, a part a few ulps wide. Is any answered ask under the image's true speed?
2. **No refusal is false now.** Find a net whose image stands off the chart's singular set and which still answers `ThroughSingularSet` (the unproved sector condition is where to look: a part whose restricted box is wider than its piece's radial hull). If one exists: which type does the mesh give it, on what body could a user have it, and is that the false `ThroughPole` of item 6 again?
3. **No face of the base moves, and no face of your head moves that should not.** Per patch, over `mesh` (and `sweep`'s ci set if you ran it before): against `1a07effb9fa` only faces with a projected-spline boundary differ; against the head you reviewed, say what moves under the restriction (the claim is: triangle counts identical on the corpus).
4. **The eight-mutant table is true**, each mutant red on the static rows named without the search, and "the piece breaks not cut at" caught by the quarter row alone. Then write mutants it does not list (the restriction read at the wrong part; `piece_controls` at the asked span and not the part; the uncertified-bound arm answering; the `partial_cmp` arm skipping where it should refuse): which survive?
5. **The search row cannot pass vacuously**: its floor is 3 in 4 asks answered (93 in 100 unmutated, 48 in 100 under the whole-box mutant). Is the floor a margin or a fit? Does it draw what item 4 asked (not one shape)?
6. **The closed overlap is not equivalent to the open one**: the PR body now says a span ending on a kink must read both sides, and that one review's "agree on spans of nonzero width" is wrong pointwise. Decide it.
7. **The arms said unreachable are** (`NetUnbounded` on ends that do not compare; the `assert!` that some part was read), and nothing takes a carrier it must not be given (item 18: `conic_speed`/`line_speed`/`net_stretches`, no `unreachable!`).
8. **Items 8 to 17 and 19, 20 as the list asked**: one sampler, one home for the ball and the δ, one pairing of pieces to spans (and what of the `accel` twins), the docs trued, the cost marked measured where the next reader looks, the filings. Any new duplicate the pass introduced.
9. **The rows at every ε.** `spline_section_trims` carries no stand-down: 7 to 13 s a row at ε 1e-6, 58 to 191 s at 1e-9, 160 to 1,472 s and about 6 GB a row at 1e-12 (so two at a time on 16 GB). Say whether that time and memory are this change's or the boolean's (the bodies' build), and whether a row that size belongs in the set the nightly runs at 1e-12. You need not run all seven at 1e-12; run what settles it.
10. **What ran on which tree is as the PR body says**: the slow rows at ε 1e-6 and 1e-12 and the mutants ran three commits before the head; the seven reds on the head are main's (each red on `1a07effb9fa` alone). Hosted CI on this head: lint, mesh-budget, app and demos green; `test (kernel)` red on main's endpoint-read census (`lift.rs`, `injective.rs`) and main's fast-set time bar.

Beside these, the style lane in full on the delta (`docs/prompts/reviewer-style-lane.md`), and the cost: every ask still rebuilds the whole net's interval pieces. Is any row of the corpus or of `mesh` slower on this head than on the one you read by more than noise?

## Report

Verdict (APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS); findings by severity with `file:line`; per claim, what you ran and what it showed; what you did not run; the rubric as in your first report. Send interim findings as you have them if any is a MAJOR.
