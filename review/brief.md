You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10462 (draft), branch `ovoid/plane-instance`.
- **Frozen head: `57bf59f0a1c4f2e3bc889a57312a83a24ed19072`.** Check it out by hash.
- **It stands on two other open PRs, which are not yours to review**: 10340 (`ea3e6f9efd`) and 10332 (`108c4161cf`). This PR's own changes are its commits outside those two: `crates/geom-brep/src/curve_pair/plane.rs`, `curve_pair/in_one_plane_rows.rs`, the refactor in `curve_pair/pose.rs`, `closed` and `Found::read_placed` in `curve_pair.rs`, `on_surface.rs`, one gate's list, and the docs. To see them alone, diff the frozen head against `git merge-tree --write-tree ea3e6f9efdd1708b8205816cc341614d6f53332e 108c4161cf147e606cc03beba43d2609d3cfd06a` (it merges clean). If a fault that you find is in one of those two, name it apart.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the spec `work/ovoid/two-curves-in-one-plane-meet-by-the-in-plane-arms.md`, `crates/geom-brep/README.md` "Two curves" (C5), and DESIGN's `[verdicts]`, `[simple.conditioned]`, `[unrepresentable]` and `[one-way.readings]`. Then `curve_pair/plane.rs` whole, and the changed parts of `pose.rs` and `curve_pair.rs`.

## What the change is

Two edges of one plane face, or two segments of one sketch, lie in one plane. The general reader, `curve_pair::meet`, does not know that. It measures how far apart and how tilted the two curves are in space, which is only rounding here, and so it can refuse pairs with a plain answer. `InOnePlane` holds such a pair by its type, puts both spans in the plane's own coordinates with height exactly zero, and then uses the same in-plane formulas. Ev ruled (PR 7290) that coplanarity is given by the type and never read.

The danger is a wrong answer without a word: a missed meeting, or a meeting at the wrong place. Profile validation, the face checks and the census are all meant to move onto this door.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **Nothing reads height, tilt or offset from the plane**, on any path from the two constructors to the answer, refusals included. What the "coplanarity is given" flag skips would have read zero.
2. **No meeting is lost by the way a root is settled.** `Found::read_placed` decides no gap where a place is off its span, so a wrong foot on the second curve reads as no meeting. Attack the foot: ellipses of high aspect, a root near an end, at the seam, at a full turn, with a parameter span that starts at a phase of its own or lies turns away, and both orders. Compare against an oracle of your own over random pairs with a meeting built in.
3. **No false meeting, and no meeting at a wrong place.** The point handed back is on the caller's own curve, or is its own end, and the parameters are the caller's own, on a turned plane, for reversed arcs, and in a sketch.
4. **Charting an edge loses nothing that matters.** An edge can stand off its face by up to the band's zero, and be tilted: a tilted circle's projection is an ellipse, and it is charted as a circle. Bound the error, and look for a pair whose answer it moves. Then an edge that stands definitely off its face, on the right record: what does this door answer, and is any caller told that it no longer catches that?
5. **The two constructors are the only doors**, and neither lets through a pair that is not in one plane. `SketchSpan` values from two different sketches can be put together: is that said, and is it right?
6. **The lowering of a sketch segment is exact**: both senses, a full turn, a nearly full turn, an arc of 1e-6 rad, a radius of 1e6, a stored end that is a little off its carrier. "No angle is computed" holds.
7. **The chart's origin.** It is the middle of a box at `Interval`, entered by `Real::from_place`, and a gate's list was extended for it. Is that right under DESIGN's scalar rules (the derivative at `Dual`, a box over a parameter), and does the answer depend on which span comes first?
8. **The refactor of `pose.rs` changes no answer of `meet`**, for lines with conics above all. Every reader of `meet` runs that arm. Compare old and new over a population of your own, logs of decisions included.
9. **What it decides is right where `meet` refuses**: ellipse with circle and with ellipse, crossings and touches, over positions, aspects and ε from 1e-6 to 1e-12, in `f64` and `Interval`. The author's oracle for touches is only the point that they were drawn at.
10. **The meeting's kind and the span clearance come through as on the two base PRs**, with the touch's arc on the caller's own parameters.
11. **The refusals are honest**: another record, no plane, no arm for a spline or a spiric, a segment that is no span. Nothing falls through to the 3-D walk.
12. **The rows can go red.** Run mutants of your own choosing. The author's eight ran before the last merge.
13. **The five differences from the spec are sound**, and there are no others.

## How to work

- Build and test locally. Wrap heavy cargo commands in `local-scripts/with-build-slot.sh`. Split slow commands and run the independent parts at the same time where the machine allows it.
- Put your probes and mutants on your own report branch, named below, and never on the PR's branch. Do not comment on the PR.
- **Lane isolation.** Another review of this PR may be under way. Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch, nor new PR comments. If you see anything of it by accident, say so in the report.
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
