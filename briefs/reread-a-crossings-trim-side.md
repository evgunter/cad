# Re-read: PR 9799's fixes, at `faefbf0f6a7`

You reviewed this unit at `a52814f0f6a`. Its lane has since worked a list of 16 items, made from every finding of the review round: `briefs/fixes-a-crossings-trim-side.md` on this branch. `briefs/reviewer-common.md` still holds, blinding included.

**What to read.** Four commits: `3739a95dfe3`, `85d01a6e880`, `f155c6b4bd6`, `faefbf0f6a7`. The merges of main between them are not yours. The PR body is updated. It is one read of the fixes, not a second review of the unit.

**What comes after you.** The lane is merging main once more, because PR 9771 (`9c644a70557`) changed what `composite/walk.rs` answers at an end that the band reads ON. The lane then measures the 24 refused cubic bodies again. If you read those, read them on a merge with main.

## Claims to falsify

1. **`carrier_distance::between` (`Stored::until`).** `Stays` is a certificate: every point of the run is within the band's zero of the surface. `Leaves` rests on a point that was read. All else is `Undecided`, and refuses. Look at the piece bound at a cone (`cone_reach`, new), at a rational spline, and at the bound scaled by `to_zero`.
2. **Your row and the other for item 1 are closed by the principle and not by the poses.** Look for a curve that leaves the band and comes back, which is still read as one meeting with a trim edge. Look also for the opposite: one meeting that is refused, or read at the crossing's own point, because a run was `Undecided` or `Leaves` wrongly.
3. **`Stored::near` holds every place that can be one with the crossing**, so step 3 (the crossing's own point answers) skips nothing it owed.
4. **One list, one check** (item 2): the boundary pass's meetings and the fallback's points are asked the same questions, and two that stand apart refuse at every scalar.
5. **`stored_beside`'s tangent** is the model's for an edge that is a line, a conic or a spline, and at a vertex, at `Dual<f64>` and at `Dual<Interval>`. It refuses where the slope is flat. The member's own parameter really does not enter. The row covers a line and a cubic: try another kind.
6. **The remaining items are done as the list asks**, or the body says why not. Item 7 (one contradiction, one standing) and item 5 (the words a user reads) are the two that are easiest to half do.
7. **The new rows pin what they say.** The body reports thirteen of fifteen mutants red. Run those that guard claims 1 to 4, and one or two of your own.

## Your report

At most 120 lines: a verdict on the fixes, whether each of your first findings is closed, the new findings, and the claims. Say which of them must land before a merge. Push rows worth keeping to `scalar/review-trim-side-q`.
