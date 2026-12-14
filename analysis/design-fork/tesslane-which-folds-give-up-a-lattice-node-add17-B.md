TESSLANE fork 12, designer, on addendum-17-for-B.md. (Nothing run.)

**The run's origin: the bent pipe decides between the two wordings.**

On a cylinder, a torus elbow and a second cylinder joined through two meridian circles, the three faces lay lattices whose lines cross the same thing, the angle round the tube: u on each cylinder, v on the elbow. The two shared rims are circles, each with one axis, as the other designer says; but they are two different axes (the tube's direction at each end of the elbow), and neither is the elbow's own axis of revolution. So "a rim is a circle and a circle has one axis" is true of each rim and does not make the run coaxial. "In equal angles about its axis" has no single axis to mean here.

What the three faces do share is each rim. On a shared rim the two faces' coordinates along it differ by a fixed offset and direction, so a division laid in one face's chart is a definite set of points on that rim, and the next face reads those same points in its own chart. That is all the rule needs, on the bent pipe and on a coaxial run alike. On a coaxial run it happens to be equal angles about the common axis, which is the other designer's picture as the special case.

**The fragment and the means I would sign, and think they can:**

In the sentence, "the axis is divided once, from the chart's origin, at the finest step…" becomes
> the axis is divided once, into equal parts, at the finest step anything in its run asks, rims and lattices alike (…)

and today's means gains
> one face's chart fixes where the parts fall, and every other face of the run reads the same points through the rims it shares; which face is chosen from the run's geometry and keys, never from the order faces are visited.

I take the other designer's two points whole: the reference is picked deterministically (`[determinism]`), and each face computes its columns and its rim points from the same per-face reading, so a rounding between two faces' readings of one point is under what the fold read resolves.

**Whether it closes.** I asked in my last reply whether the offsets can fail to close round a loop of faces. The bent pipe makes the case concrete: a pipe that closes on itself out of plane (elbows in different planes joined into a loop) carries the tube angle round the loop and need not bring it back to where it started. Each step is exact; the sum round the loop can be any angle. For such a run "divided once" is not achievable: at one rim of the loop the two sides' lines disagree by that angle. It cannot happen on a coaxial run or on an open chain like the bent pipe. So:
- the arm should count runs holding a loop of faces whose offsets do not sum to a whole number of steps (I expect none on the ci set);
- the rule should not claim such a run. The unit refuses it typed or leaves one rim of the loop outside the division and says so, with a tracker row and a constructed body. No words in the sentence; one line in the PR body that the case exists and is not reached.

**The two lane reports: what each changes.**
- *The near pairs' trace:* nothing in the text. It confirms that every rim end on those bodies is joined by a u-holding edge, and that exactly one end reads one ulp off the ruling's u. Under one division that end never meets another rim's end, and against a division point it is decided by position in space, so the ulp does not matter. It is a good control for the corrected arm: the notched pipe, n a multiple of four, that vertex. The closure-made pairs belong to the cut, which is not the means.
- *The digest and byte rows:* they print and pin nothing, so my withdrawal in round 8 of "every digest pin passes" as evidence was right for a simpler reason than I knew. The row the lane words is the one to file. The rows that do pin bytes (two in `route_rows`, the wrap-tip cap) moved under the arm, as they should, and are the PR's to re-bless.

## For Ev
Not ready; same list as my last reply. One line to add to the PR body when it is: a run that closes on itself with a twist cannot share one division and is not claimed.

## For the orchestrator
- If the other designer signs the fragment and the means above, the sentence has no open words. What remains is the corrected arm's run.
- For the arm: lay the division in one face's chart, carry it through shared rims by each rim's offset and direction, and log per run whether every face was reached consistently by every route.
