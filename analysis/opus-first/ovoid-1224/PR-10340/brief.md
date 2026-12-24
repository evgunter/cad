You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10340 (draft), branch `ovoid/spans-apart`.
- **Frozen head: `f5d63dee5c5e9e9dc54bfef700d3eca8cb2bf041`.** Review that commit, against its merge base with `origin/main`. Check it out by hash.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the spec `work/ovoid/a-pose-proves-two-spans-apart-from-their-covers.md`, `crates/geom-brep/README.md` "Two curves", and DESIGN's `[simple.conditioned]`, `[verdicts]` and `[one-way.readings]`. Then the module docs of `crates/geom-brep/src/curve_pair/pose.rs`, and `crates/geom/src/cover.rs` where the change reads it.

## What the change is

`curve_pair::meet` answers where two curve spans meet. It used to refuse whenever the two WHOLE carriers came within the tolerance band of touching, even far from both spans. A new stage (`EdgePairPose::SpanClear`) first tries to prove the two spans apart, from lower bounds on their distance read off their covers.

The danger is one-sided: a wrong "apart" silently drops a real meeting, for every consumer of the reader (at-rest validation, the census, booleans, lofts).

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No pair of spans with a meeting, or in the band's gap, ever reads apart.** Look for a counterexample by a search of your own that does not reuse the author's generator: tilted planes, arcs that wrap the seam, near-full and very short arcs, closed conics, ellipses of high eccentricity, spans that meet at an end, lines with a distant parameter origin, radii from tiny to very large, centres far from the origin, at ε 1e-6, 1e-9 and 1e-12, in `f64` and `Interval`.
2. **Every bound is a true lower bound.** For `range_about` and `range_along`, check the cover really holds the span, as they are used here, and that the "whole carrier" bound is about the right carrier. Check degenerate directions: a zero chord (a closed or almost closed arc), an end that lies on the other span, a foot at an end, a NaN or an infinity.
3. **The rounding charge is enough, and it is legitimate.** `[simple.conditioned]` says that nothing charges rounding. The code marks one `far-centre` charge. Is that marker's class right here? Is the charge big enough where the terms are large, and could the margin have been posed so that it needs none?
4. **Every verdict that moved was a refusal that became an answer.** The PR rests this on a comparison with the stage off, over the suites. Would that comparison have seen a wrong answer? What population does it miss?
5. **An answer about one curve is left alone.** Two spans of one carrier must still say `shared`. Attack `decides_one_curve`: pairs near its edge, both orders, and pairs where it escalates.
6. **The log is honest.** Readings that are tried and dropped leave nothing on the k_stats log, and one that answers is recorded once. Check this against the reader-door rule that the marker cites, and check that nothing that binds is hidden by the drop.
7. **The answer does not depend on the order of the two spans**, and `f64` and `Interval` agree wherever both decide.
8. **Splitting the router into `screened` and `route` changed no other answer**, for line–line pairs above all.
9. **The rows can go red.** Run mutants of your own choosing. Check that the five older rows that were re-posed still test what their names say, and that the re-pinned count (928 to 936) is right rather than merely new.
10. **Removing `Pose::Concentric` lost nothing.** No reader told it apart from `Pose::Apart`.
11. **The README sentence says what the code does**, principle first, and its *Not yet* is accurate.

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
