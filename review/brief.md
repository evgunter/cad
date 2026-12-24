You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10355 (draft), branch `ovoid/ellipse-segment`.
- **Frozen head: `71c621122ca3cfb927d39a04aa737d9b51717213`.** Review that commit, against its merge base with `origin/main` (`3ce826a0c5`). Check it out by hash.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the spec `work/ovoid/a-profile-segment-is-an-ellipse-arc.md`, `crates/profile/README.md` "The profile loop: format and tangency", and DESIGN's `[verdicts]` (`[verdicts.consumers]` too), `[simple.conditioned]`, `[loud-failure]` and `[one-way]`.
- **A question that is open and not yours**: PR 10422 asks Ev whether the refusal of an almost round ellipse (`EllipseNearCircle`) should exist at all. Take it here as the spec has it. Say only whether taking it out later would be a change in one place.

## What the change is

A profile's outline is made of lines and circle arcs. It can now hold an arc of an ellipse too, up to a whole one: stored, checked, lifted to 3-D and drawn. Nothing can use one yet: every pair with another segment, every sweep and every reader that has no arm for it must refuse by name. So there are two dangers. A stored ellipse that disagrees with its own vertices could be accepted, and a reader that was missed could quietly treat an ellipse as something else.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No inconsistent ellipse arc validates.** Attack each condition with a table of your own: a start or an end off the carrier along either axis, a sweep of the wrong sense, one that lands a turn away, one of a full turn and a little more, a full turn between two vertices, a sweep of nearly zero, a direction that is not a unit, semi-axes that are negative, zero, NaN or infinite, an aspect of 1e6, centres far from the origin, at ε 1e-6, 1e-9 and 1e-12, in `f64`, `Interval` and `Sym`.
2. **Every margin is a true length, or on the safe side of one.** The start is read as `(n − 1)/‖∇n‖`. That is first order: how far off is it for a very flat ellipse, and near the ends of its long axis? Could it accept a vertex that is more than the tolerance off the curve, or refuse one that is on it?
3. **No consistent one refuses.** Generate good arcs over the same ranges, and see what comes back.
4. **The junction's lever is right.** It is the conjugate semi-diameter, bounded by the chord. Is the claim behind it (some point of the leg stands at least a third of the lever away) true for a SHORT arc, and not only within a quarter turn of the whole ellipse? It was checked numerically and not proved: prove it, or break it. Then test joints at the sharp and at the flat end, against a line, a circle arc and another ellipse arc.
5. **The README's clause still holds**: a sweep is one `4·atan`, or stored as authored, and never a difference of angles. Nothing re-derives the carrier from the vertices.
6. **No condition is decided twice, and none is missed on another door.** `map_scalar`, the canonical form (which reverses a loop), an open path, and import each keep an ellipse's sweep, sense and phases right. Reverse and map one, and compare.
7. **No reader was missed.** Repeat the author's sweep with your own method, which must see the helper functions and the glob imports that theirs could not. Drive an ellipse segment at every public door that takes a profile or a loop and look for a panic, a wrong number or a silent omission: area, centroid, winding, bounding boxes, names, pick and hover, the mate reach, export, `lift`.
8. **Every refusal says what is true**: that the profile is valid and the kernel's part is unbuilt, with the right row, and is reached where it says. `Unbuilt` wording against a profile that is really invalid would be a defect.
9. **The lift is exact**: points, tangents and ends agree between the 2-D segment, the B-rep sketch segment and `Curve3::Ellipse`, for both senses, for `a < b` and `a > b`, on a tilted plane, and in `Interval`.
10. **Lines and arcs are untouched.** Nothing that validated or built before answers differently: no moved verdict, margin, golden or `k_stats` record. `value_channel` in place of `HoldsNoDirection` loses no check.
11. **The mate reach and the viewer's extents bound the ellipse** from any origin and for any arc of it.
12. **The rows can go red.** Run mutants of your own choosing, some of them in the refusals.
13. **The five deviations that the PR names are sound**, and there are no others.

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
