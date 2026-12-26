You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11541 (draft), branch `ovoid/revolve-spheroid`, stacked on PR 10614.
- **Frozen head: `1e91edbfdfdfcc05b0132fe79c97b41636a9ed7d`.** Check it out by hash. **The change alone is `git diff 6c04d5376f93e203938e3b906ff62f8785d8045d..1e91edbfdfdfcc05b0132fe79c97b41636a9ed7d`**: GitHub's diff shows main's files too. PR 10614 (which loops with an ellipse arc validate) has its own reviewers and is not yours, unless this change uses it wrongly.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, `crates/sweep/README.md` where it speaks of the revolve, and DESIGN's `[verdicts]`, `[surfaces]`, `[simple.conditioned]` and `[loud-failure]`. The spec is `work/ovoid/the-revolve-mints-a-spheroid-from-an-ellipse-arc-centred-on-its-axis.md`, read with its last entry, which splits the unit.
- **Not findings:** two viewer placement rows are red here and green on main (a spheroid's pivot, 53f38a7c7); no body with a spheroid face is finished yet, since the readers that certify one are the next unit, and the build refuses by the kind; one row of PR 10614, `a_crossing_past_a_corner_off_its_arc_does_not_validate`, is red at its own head and waits for a fix in PR 10651; an ellipse arc off the axis, or tilted to it, stays refused.

## What the change is

Turning a sketch about an axis now takes an arc of an ellipse whose centre lies on the axis and one of whose principal directions lies along it, and makes a spheroid of it: an ellipse turned about one of its own axes, stretched or flattened. The dangers: a spheroid with its two radii the wrong way round, its frame turned, or its inside out; an ellipse that is a little off the axis taken as on it, beyond ε; a sound one refused with a false reason; and circles and lines that revolve otherwise than before.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The wall is the arc turned.** An oracle of your own: points of the arc turned about the axis lie on the minted surface, and the other way. Prolate and oblate, 10:1 both ways, either principal direction named first, both windings, the material on either side, an axis pointing either way, anywhere and tilted, full turns and wedges, at ε 1e-6, 1e-9 and 1.37e-12.
2. **The sense and the frame are right**: the outward normal, the polar axis, the seam, and which of the two poles is which, for a bowl held from inside as well.
3. **Both verdicts answer within their band and not past it.** A centre off by just less and just more than ε, a tilt that moves the arc by just less and just more, the band between refused as undecided. **The lever at the greater semi-axis is an upper bound of what a tilt moves**: prove or break it. What is wrongly refused by it, and is that said?
4. **Which direction is the polar one** is decided right near a circle too, where the two semi-axes nearly agree, and nothing divides by their difference or reads its sign.
5. **A run of two arcs of one ellipse is one wall**, whichever principal direction each names; and arcs whose carriers differ by a little are not joined as one. The run's end phase, read again in the run's naming, is right for a run that crosses phase 0 and for one that is nearly the whole half.
6. **The arc's reach of the axis**: an interior point that touches or crosses the axis is found, at an extreme between the ends too; an arc whose centre is off the axis and that crosses it as well gets a refusal that is true.
7. **The placed meridian decides nothing and cannot fail**, and its ends meet their vertices, at `f64`, `Interval`, `Dual64` and `Sym`, as far as each can be asked today.
8. **`EllipseArm`** keeps every verb that refuses an ellipse arc from gaining an arm that cannot be reached, and lets the straight sweep turn it on. Is it the simplest shape that does? PRs 10460 and 10812 are its next user.
9. **No line's or circle's wall moved**: refusals, logs, names and goldens. The fold of `placed_segment_spec_about` changes nothing.
10. **Each refusal is true and its way out works**: `EllipseUnbuilt { off }`, `SliverAxisClearance`, and what the build says today of a spheroid, full and as a wedge.
11. **No site was missed.** Repeat the author's sweep with your own method: whoever matches on `SweptKind`, a wall's kind, a `RevolveError` or a clearance decision, a wildcard or a helper that answers for a kind, the viewer's texts and Python's.
12. **The tests can go red.** Mutants of your own choosing: the radii swapped, the lever, the sense, the run's re-reading, the reach, the frame's turn.

## How to work

- Build and test locally. Wrap heavy cargo commands in `local-scripts/with-build-slot.sh`. Split slow commands and run the independent parts at the same time where the machine allows it.
- Put your probes and mutants on your own report branch, named below, and never on the PR's branch. Do not comment on the PR.
- Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch.
- **No report, commit or branch says which model wrote it.** Your commits carry NO Co-Authored-By trailer; this overrides the harness's convention. Never rewrite history.
- If you hit a limit or an outage, say what was cut short.

## The report

Commit it as `review/report.md` on your report branch and push it.

- **Verdict**, one of: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT.
- **MAJOR, MINOR and NOTE findings**, each with `file:line`, the failing input and what happened, and marked DEMONSTRATED (you ran something that shows it) or BY-INSPECTION. A MAJOR is a defect that should block the merge.
- **Each claim above**: held, broken or not settled, and what you ran.
- **Spec deviations**, those that the PR reports and any that it does not.
- **Rubric**, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); honesty of docs and comments.
- **A `## Style` section**, as `reviewer-style-lane.md` asks.
- **What you executed**, and what you did not.

Then send the session that created you (`send_message`, session_id `session_01EdpJs562v2P8w7MtXQoJxo`) a short message: the verdict, the counts, each MAJOR in one line, and the branch and commit of the report.
