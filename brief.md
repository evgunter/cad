You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10651 (draft), branch `ovoid/seg-differential`.
- **Frozen head: `929b0f5a22445fc83f8ecbc483fb4dc08b7949e9`.** Check it out by hash. Its diff is against its merge base with main.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the rows in `work/ovoid` that the PR closes, `crates/geom-brep/README.md` "Two curves" (C5), `crates/profile/README.md`, and DESIGN's `[verdicts]`, `[simple.conditioned]` and `[unrepresentable]`. Then `curve_pair/pose.rs`, `curve_pair/plane.rs`, `Meetings` in `curve_pair.rs`, and `crates/profile/src/plane_differential.rs`.

## What the change is

`geom_brep::curve_pair::InOnePlane` says where two lines, circles or ellipses in a plane meet. It answers one point for a whole stretch in which the two stay within the tolerance ε. At a vertex that two edges share, that point is the vertex, and a caller excuses it. So a second crossing beside the vertex, within the same stretch, was excused with it.

Now `Meetings::joined` names what each stretch took in beside its point: another crossing, a touch, or a span's far end. A caller excuses a shared vertex only where nothing is joined to it. The second half of the PR is a differential: the reader against `profile::seg`, the reader that validation still uses for lines and circles, over drawn pairs.

The danger is a crossing that is not named: PR 10614 validates loops by this, and every solid is made from a validated profile. The second danger is a sound joint that is named, which refuses a right drawing.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No second crossing is silent.** Wherever two spans meet again within the stretch of a meeting, `joined` has it or the reader refuses. Draw folds and cusps at a shared end, for all pairs of line, circle and ellipse: lenses from far under ε to many ε deep and long, at the ellipse's flat and sharp ends, tiny beside large, near-equal curvature, near-concentric, at the origin and 1 km off. Judge by an outside distance or by exact arithmetic, and by neither reader.
2. **A sound joint has nothing joined**: corners of any angle, smooth joints, a cusp drawn exactly or a rounding off, as `seg` excuses them.
3. **The far end**: where a stretch runs over a whole span, it is said, a span shorter than ε included.
4. **`InOnePlane::sharing` is needed, and is enough.** A caller that forgets it is told so by the type, by a refusal or at least by the doc.
5. **Two ellipses**: that arm offers every root and otherwise refuses, so no fold gets through.
6. **Over a box** (`Interval`), what `joined` says holds for each member, and an empty `joined` is true of each. At `Dual64` and `Sym` nothing is weaker than at `f64`.
7. **`Range::rootless`** charges rounding at one new site, against `[simple.conditioned]`, and carries the gate's marker. Is the charge needed, is it no wider than the rounding that it stands for, and is there a form of the reading that is conditioned well enough to do without it?
8. **What the PR says it leaves out**: two edges that stay within ε for a while and then part on the same side are not named. The instance excuses joints of that kind which `seg` refuses. Are the stated numbers and the stated reason right, and does any of these joints hide a crossing?
9. **Every other answer is unchanged**: the meetings, kinds, sides, places and refusals of every pair without a second root in a stretch, and every reader in space (census, `half_angle`, ring paths, the walk), which do not read `joined`. Compare with the base over a population of your own.
10. **The differential proves what its docs say**: its draws reach the hard cases, its list of excused differences excuses no wrong answer of the reader, `SEG_REACHES` and the other bounds are derived and not fitted, and it goes red when either reader is broken. *Known*: `every_draw_of_the_reach_fuzz_agrees` failed once at ε 1.37e-12 on 67ab8547a4, and the seed was not kept. Find such a draw at this head, or say over how many seeds there is none.
11. **The rows can go red.** Run mutants of your own.
12. **The differences from the rows' specs are sound**, and there are no others that the body leaves out.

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
