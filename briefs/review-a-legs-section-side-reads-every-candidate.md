# Review brief: PR 9176, a leg's section side reads every candidate

- Unit row: `work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md`.
- Implementer brief: `briefs/a-legs-section-side-reads-every-candidate.md` on `scalar/briefs`.
- PR 9176, branch `scalar/a-legs-section-side-reads-every-candidate`, FROZEN HEAD `c6a70a192` (run `git rev-parse` on it for the full sha). It is stacked on PR 9147 at `4c9c76dfd`, and the review is of 9176's own diff: `git diff 4c9c76dfd...c6a70a192`.
- Tier: SINGLE, FULL.
- Ratified text: DL5.2, `[ev]` 8145 and 9134 (the readers' rule: a further condition is a decision read at the admitted value; a reader of a searched crossing decides for every candidate), DUAL-DESIGN DL1, and DESIGN `[simple.conditioned]`.
- Rows go on your own branch `scalar/review-legs-section`, pushed. Your commits carry no trailers, and your report names no model.

**The base is moving; the moving part is not yours to review.** 9147's fix pass is running now, in brief `briefs/fix-the-composite-states-its-enclosure.md` on `scalar/briefs`. Among other things, it halves an f64 bracket until its ends are adjacent floats. That should remove the 209 f64 refusals in four topo rows that this PR's body reports. It also corrects the text on `Stretch` at Interval. A separate design question is open on what an f64 crossing states when its root is ill-conditioned. Do not review 9147's diff, and do not report its known findings (non-adjacent f64 brackets near parameter 0; `Stretch` at Interval) as this PR's. Do say where 9176's code or rows depend on either in a way that would break when they change.

## Claims to falsify

1. **`keep` decides for every candidate.** For `Each::One`, `Each::Every` and `Each::Stretch` at f64, Dual64 and Interval, a meeting is kept or dropped on the side every scalar shares. Two definite differing sides, or a `Stretch`, refuse `MeetRefusal::Reach { door }`. A refusal at any scalar is that refusal. Check it with your own fixtures, including ones the PR does not build: a curved spline edge, a knot crossing, and a crossing near either end. Use an exact oracle where you can.
2. **The `region.rs` `landings` arms are right.**
   - Is a composite `Reach` blocking the path on the edge (`RayFault::Blocked`) the right reading, against how that function reads the door's other limits?
   - Is the `unreachable!` for a `Reach` from any other door truly unreachable? Look for every door that can propose a searched crossing of a leg's plane: the line × chart door, the pcurve doors, and the conic doors' searched arms. A production panic on a reachable arm is a MAJOR.
3. **The hand-ons are sound.** `OnEdge::Inside { t: m.place.value() }` and `m.place.point()` hand on a candidate that stands on the side its meeting was kept for, at every scalar, given what the storing door stores. Check this at Interval, where `value()` is an enclosure, and at a dual.
4. **What moved is what the body says.** On the frozen head:
   - Measure the refused readings: the four topo rows and the 209 readings.
   - Check for any user-visible verdict that moved and that the body does not list. Look at body rows, the sweep crate, and the python suite (build `pncad-py` at head and base) where it reaches a leg.
   - Say which of the moves the base's adjacency fix will undo, and which it will not.
5. **The rows can go red.**
   - Re-run the three mutants.
   - Is the far-parameter witness (`[1e9, 1e9 + 1]`) a fixture a user can reach? Is its knot vector one the tree admits?
   - Does any assertion hold only because of today's 64-halving backstop or today's Interval `Stretch`? Either will change.
6. **The `LegOverEdge` arm.** The PR body says no searched door proposes there, because a leg is a line or a conic and the edge is a circle, ellipse or spiric. Check it.
7. **The filed rows are right.**
   - The P1 row on non-adjacent brackets near parameter 0 and the P2 row on Interval `Stretch`: are they correct, and do they duplicate 9147's fix pass? If 9147's fix pass closes the P1 row, say so; it is noted here.
   - The P3 row `work/splice/a-departures-stretch-ends-at-the-next-crossings-candidate-alone.md` is by inspection. Is it a real defect? Demonstrate it, or say it is not one.
8. **The sweep.** Check the pattern's blind spot. Is there a reader of a searched place that decides on the candidate alone and that neither pass found?

Point the style lane at the new `every_candidates_side` beside `face_reading.rs`'s `every_candidates_walk`: one shape in two homes. Also at the new `MeetRefusal::Reach` variant against `Unsettled::Reach`.
