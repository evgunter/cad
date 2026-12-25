# PR 11062: the review's findings, ruled

The review is `reviews/PR-11062.md` on this branch. Verdict APPROVE-WITH-FIXES, no MAJOR. The branch is unfrozen: push your merge of `9e20472f1f9` with these.

1. **M1, TAKEN, as a change of my own ruling.** Give the range without a comparison: `(lo.min(hi), lo.max(hi))` of the two inner ends, at a Zero miss. Where the bounds meet that is their common part. Where they miss, both were true bounds, so the miss is rounding and the truth lies between. Then no scalar takes another route, the hull goes, and so does the doc's sentence on what a box may refuse. The reviewer's row `a_narrow_bound_within_a_wide_one_is_kept_at_the_box_scalar` comes in, and your touching-ends row asserts the range and not `is_ok()`. If a box still answers less than `f64` somewhere, say where.
2. **M2, TAKEN**: the three stale descriptions of the ball's reading.
3. **M3, TAKEN**: words for `ClaimRead::BoundsMeet`.
4. **N2, TAKEN**: an in-band miss of two bounds is not a stand-off in the band, and `census::one_carrier` cannot tell. Make the type say it (an arm of its own, which refuses as undecided and never panics), rather than a check in the census.
5. **N1, a loss against main that this review found**: `knob_beside_its_turn` at bare `Interval` refuses `CurvedPierceUnsupported`, and main at `06416d11d66` builds it. Trace it; it is not fixed here unless it is this PR's own reading. List it in the body with the others, whichever way it falls.
6. **N3, TAKEN if the guard is dead**: drop the `deferred::discharge(ball)` guard, or say in a line what it is for.
7. **N4, N5**: nothing to do; name N5 (the least ε) in the body if you quote that ε.
8. **Rows to keep**, as the reviewer lists them, but for the red knob row, which waits for 5. The three `discs_of_a_*` only if they hold in CI's stack.
9. **Style**: 1 TAKEN (it is M2); 3 and 4 TAKEN (they are 1); 5 TAKEN: the washer's doc keeps the present counts and what makes them, and not the history; 6 TAKEN: the scene's name and header say what it builds; 7 TAKEN. 2 ARGUED DOWN here: cylinders keep their second path, since folding them in would move their verdicts in a PR that is about something else. File it P3 if you agree that one path would do.

Then: the fast sets of the four crates at 1e-9; the changed rows at 1e-6 and 1.37e-12; clippy with all features; the gates; the Python crate. Report at most 25 lines.
