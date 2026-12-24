# Review: the run between two splines (FULL)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: that page is the second half of this review, beside the claims below.

**PR evgunter/cad#10420**, `embed/a-splines-run-is-read-from-its-own-ends`, at the frozen head `55dcada0c74`, on main.

Read the PR body; all of `crates/geom-brep/src/extent/near_run.rs`, its module doc first; and what `Chord` calls for a carrier's cover, support and rate.

**Terms.** A **near run** certifies the distance between two pieces of curve from below: it holds pairs of smaller pieces, cuts the pair whose bound is least, and its **low end** is the least bound left. Readers all over the kernel take that low end for the truth: a clear on a low end that is too high is a silent wrong verdict. A piece's bound is read off its **chord**: how far the piece bulges off it, and how far the piece runs on past its ends along it.

What was wrong: where the piece's rate along its chord is not certified positive, how far it runs on was read as a difference of two supports taken from the world's origin, whose rounding does not shrink with the piece. What is new: it is also held by how far its cover reaches from each of its own two ends, and the lesser is taken.

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **The new bound holds every point of the piece**, for every kind of carrier that comes here: a line, a circle, an ellipse, a spiric, a spline of one span and of many, with a knot repeated, with weights, closed, and a piece that turns back along its chord. Fuzz it against points sampled on the piece, at enclosures of width 0, 1e-12, 1e-9 and 1e-7, near the origin and 1 km out.
2. **The lesser of two upper bounds is taken for one and the same direction and end.** Look at signs, at which end each belongs to, and at a chord of no length.
3. **No pair that passed before is now worse**, in its bound or in its cuts.
4. **A run's low end is never above the true distance.** Against brute force, on pairs whose least distance is at an end, inside, and along a whole stretch.
5. **No other reading in `extent/` has the same shape**: a local length read as a difference of two values taken from far off. The author says what a search found. Search in another way.
6. **The cost for the pairs that never needed it**: time a run of lines and circles before and after.
7. **The rows can go red**: mutate each term yourself.
8. **The docs and the PR body** say what is true on this head. (The tracker row and the results on real bodies come from the lane beside your review.)
9. **Would you have built it so?** Is the old range still needed at all, now that the new one stands beside it?

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-splines-run-is-read-from-its-own-ends-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `SPLINE RUN REVIEW` and nothing else identifying.
