You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10614 (draft), branch `ovoid/ellipse-pairs`.
- **Frozen head: `3b19c3d0209504abca12a9e67794f1f45010fcfb`.** Check it out by hash.
- **It stands on PR 10462 (`9260f6b234`, the planar reader), which is reviewed and not yours.** This PR's own code is `crates/profile`, `SketchSpan::ellipse` in `crates/geom-brep/src/curve_pair/plane.rs`, the scalar bound at the callers of `validate`, and the docs. To see it alone, diff `9260f6b234` against the head over `crates/profile`, and over the callers. If a fault that you find is in the reader, name it apart.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the spec `work/ovoid/profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader.md`, `crates/profile/README.md`, `crates/geom-brep/README.md` "Two curves" (C5), and DESIGN's `[verdicts]`, `[simple.conditioned]` and `[unrepresentable]`. Then `crates/profile/src/meeting.rs` whole, the changed parts of `seg.rs`, and `curve_pair/plane.rs`.

## What the change is

A profile is a closed loop of lines, circle arcs and ellipse arcs. Validation asks of each pair of segments whether they meet anywhere but at a vertex that they share. Until now it refused every pair with an ellipse arc. Now such a pair goes to `geom_brep::curve_pair::InOnePlane`, and its answer is mapped to validation's. Pairs of lines and circle arcs stay on `profile::seg`.

The danger is a loop that crosses itself and validates: every solid is made from a validated profile, and nothing after it asks again. The second danger is a sound profile that is refused with a verdict that is false.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No loop with a crossing, a touch or an overlap validates.** Draw loops with an ellipse arc and a known fault, at every place: at a vertex, beside one, at an arc's middle, at the ellipse's sharp end. Judge them by an outside distance, and by neither reader.
2. **A meeting at a shared vertex is excused only where that is all it is.** *Known on the planar reader, and to be attacked hardest*: it answers one point for a whole stretch in which two curves stay within ε. So a leg folded back on the one before it, or a cusp whose curves cross again a little way from the joint, reads as one meeting at the shared end. On circles 8 such loops are known (`a_cusp_on_near_concentric_carriers_refuses_its_crossing` in `crates/profile/tests/rejections.rs`; draft PR 10651, branch `ovoid/seg-differential`, which you may read). Build the same with an ellipse arc against a line, a circle's arc and another ellipse: does a loop get through this PR? If one does, that is a MAJOR.
3. **A sound profile validates.** The bud, the lantern, a slot with elliptic ends, a vessel with 2:1 heads, a half ellipse and its chord, two halves of an ellipse, joints smooth and not, either way round, near the origin and 1 km off, 1 mm and 100 m in size, at ε 1e-6, 1e-9 and 1.37e-12.
4. **What the reader decided outranks what it refused**, and a decided part is never false because of what was left open.
5. **`MeetingUndecided` and `MeetingUnread` are treated as undecided by whoever treats `Escalated` so** (a re-run at another scalar, a bisection, a lint, the viewer, Python), and each names a way out that works.
6. **Two neighbours whose vertex is a box** validate, up to what the PR says.
7. **An arc that is nearly a full turn, and a whole ellipse**, need no `NearFullArc`.
8. **`joint_tangency`, `judge_joints` and the turn at a joint** read an ellipse arc's own tangent and arm. A smooth joint into an ellipse arc is found to be one, a cusp is refused or declared as for circles.
9. **No answer for lines and circle arcs moved**, refusals and logs included. Compare with the base over a population of your own.
10. **The narrowing**: nothing in production validates at `Sym<Dual64>`, and no page promises it.
11. **The costs are as stated**, and 149 ms at `Sym<Interval>` for the bud is not multiplied by a document that validates it many times.
12. **The lowering is exact**: the stored vertices verbatim, both senses, an arc stored by either of its axes.
13. **The rows can go red.** Run mutants of your own. The author names two that stay green.
14. **The differences from the spec are sound**, and there are no others that the body leaves out.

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
