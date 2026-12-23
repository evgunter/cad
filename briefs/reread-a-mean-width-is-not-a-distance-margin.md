# Re-read: PR 10043's fixes, at `eac59250bc6`

You reviewed this unit at `ca9bd9c3755`. Its lane has since worked every finding of your review, as ruled below. `briefs/reviewer-common.md` still holds, blinding included.

**What to read.** Two commits: `4699998e29e` and `3f2c4758a36`. The merges of main between and after them are not yours. The PR body still describes the first head, since the lane updates it when its runs end: read the code's own docs in its place. This is one read of the fixes, not a second review of the unit.

## How your findings were ruled

| Yours | Ruling |
|---|---|
| Two arcs within ε beside a shallow crossing validate (MAJOR) | accepted; your fixture is in the tree |
| A definite `NonSimple` became an escalation | accepted |
| Loops 10 to 15ε thin end a Boolean as a defect at the ring run's winding | accepted, for the tracker: the site is another unit's, and the row and the body are to say that a valid profile now reaches it |
| A 15ε square, partly revolved, refuses in words that do not help | accepted, on the row |
| `SliverLoop`'s third recourse is false; prose that the MAJOR makes untrue | accepted |
| The quarter-turn step needs `K > 5` | accepted; goes away with the rule it was in |
| Other moves not listed | accepted |
| `SliverLoop` renamed | declined: an area of exactly zero is still a sliver in the numbers stored, and the tag is public |

**The new rule.** `run_together` is gone. After every other reading, `validate::judge_opposite` reads a loop of two or three segments across itself. Two arcs are an overlap where the second's middle lies on the first (`seg::arcs_lie_along`). In a loop of three, a corner on the segment opposite it is a touch (`seg::touches`).

## Claims to falsify

1. **Two arcs.** The gap from one arc to the other's circle runs one way from each shared corner to the middle, because the middle stands on the line through both centres. So the middle's gap bounds the whole, and one middle is enough. Try arcs past a half turn, stored corners off the circles by up to ε, centres that nearly coincide, and radii of very different size. Run your 72,000 loops again: none thinner than ε should validate, and nothing that is thick should refuse.
2. **Three segments.** No loop of three that lies within ε of itself throughout validates. A corner on the opposite segment is the only way for one to do so. Look at two long arcs and a short closing line, and at a corner that sits near an end of the segment opposite it.
3. **Four and more need no such reading**, as `judge_opposite`'s doc argues: the far end of a neighbour is there an end of a segment that is no neighbour. Look for a counterexample of four.
4. **Nothing real is newly refused.** No loop that main validates, and that is more than Kε thick wherever it is not at a corner, now refuses or escalates. A thin triangle with a real height is the nearest case.
5. **The names hold.** Every loop that main refuses with a definite `NonSimple` still does, with the same kind and the same two segments. Your second finding is the row for it.
6. **At `Interval`**, a loop whose middle or corner is read over a real box escalates only where a member does.
7. **The new rows can go red.** Run the mutants that guard claims 1 and 2, and one or two of your own.

## Your report

At most 100 lines: whether each of your first findings is closed as ruled, the new findings, the claims, and your verdict on this head. Say which findings must land before a merge. Push rows worth keeping to `scalar/review-profile-width`.
