# Fix pass: PR 10933, a bound answers only on the side that it bounds

The review: `briefs/reports/review-pr-10933.md`, APPROVE-WITH-FIXES at `56eac22340f`; five rows on `scalar/review-bound-side` (`cda02dd79d`). The rule holds and nothing wrong certifies. What fails is the record beside the answer, which the drive reads first. The branch is yours again: merge your `-fixes` branch and the review's rows into it. This PR goes first of the four, and three lanes wait on it, so report as soon as the code is settled.

## Finding 1 (MAJOR), and the readings of `off_placement` that I sent you: one decision with two ends

`closed_bound::verdict` holds both ends of one quantity, the largest miss: the bound from above, and the largest *measured* miss from below. It asks about them in two decisions, so the first leaves an escalation in front of an answer. Ask once: the bound shows zero, or the measured lower end shows the miss, or it is undecided between them. The lower end costs a grid, so the door asks for it only where the bound has not answered. A passing decision then costs what it costs today, and one decision leaves one record, the one that it was answered with.

That is `between` with a lower end that is computed when it is needed, beside the reading's own proof of zero that `upper_bound` keeps. Put it where the other two-ended doors are, in one place, with its name from what it takes.

Then the other sites that hold a measured point go through it: `off_placement` in `run_fitted_checks`, `placement_terms`, and any on the list of callers that I asked you for. **If the fidelity terms can be given a measured point the same way** (a point of the pair, read only where the bound has not answered), the P2 row `a-wrong-stated-image-is-undecided…` closes here, and the six red rows go back to a shown miss. If they cannot, say on the row which cannot and why. Do not hold the PR for it.

## Findings 2 and 4 to 6: the two-ended decision itself

- **Final where no split can change it.** A split narrows the ends. Where both ends lie in one sliver, so does the quantity at every member, and no split helps: that is final. Everywhere else it is open; `at_most` and `at_least` always are, since their far end is zero or infinity. Write it once as the rule, for `Bare`, `Less` and `Identity` alike: `free_identity` is then no exception. `allowance_rows.rs:680` moves to the right side, and `face_extent`'s row comes in. PR 10934's lane has this rule from me too and takes yours when it merges.
- **One decision leaves one sample**, and it says what was answered. The branch that asks the scalar and drops the answer goes, unless something reads the scalar's own count: then say who, with a row that goes red without it. `less` asks its two ends so that no sample is left by an end alone.
- **At `f64` there is no box to subdivide.** A bound that is undecided there is the kernel's limit, whose ending exists (`Unsized::Bound`). No new words: they would be Ev's.

## Finding 3: a piece that is kept while another answers

Where a later piece places the cut-in, what the earlier ones left is superseded and is not spliced in live. If `Answering::First` serves others that want it live, the tube says so at its own call.

## The rest

- **7.** Each case of `transform.rs:1038` pins its one answer. The torus row has its premise back.
- **8.** The reads that only choose a name are detached, so that a refused envelope leaves its one escalation.
- **9.** An infinite upper area: the lower end answers alone (`at_least`). A row at the door, if no face reaches it.
- **10.** Close the `pcert` row if this PR does what it asks; re-word the other two.
- **Your own list:** the third slow row (`rest_rows::a_general_row_whose_image_leaves_the_knot_rectangle_is_not_certified`), the three of `sweep`, and what each caller holds, a bound or a reading.

## Style

Take: each door's doc says when its neighbour is wanted (`at_least` or `floor`), and the README's list is whole; the margin door `free_identity` has a name of its own beside the scalar's method; the dead arms, after a look through every match on a definite refusal of a bound; `stated_refusal`'s doc; the row that prints "the lane's gap". `let _ =` goes with finding 4.

Not taken: a new name for `upper_bound`. PR 10923 makes it the exit of a held bound, where the name is right. List its four callers in the body, with who takes each.

## Checks

The six rows that this PR reddened, slow ones named one by one; `geom-core`, `geom-brep`, `topo` fast; `sweep`'s at-rest and pcurve rows; the drive's rows in `editor-core` (`classify_replay`), with one document that goes through finding 1 if you can build it in reasonable time; the gates, clippy, the doc gate. In the body: what moved since the review, and its claim about a passing decision's record as it now is.
