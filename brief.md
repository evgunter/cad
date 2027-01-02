You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix. You are its only reviewer.

- PR: https://github.com/evgunter/cad/pull/12474 (draft), branch `ovoid/revolve-spheroid`, base main.
- **Frozen head: `6a79578bc1a41f09fa9f75c65a116a095fa2322e`.** Check it out by hash. The change is `git diff 1f0510fcfa26..6a79578bc1a4`: some 200 lines in `crates/geom-brep/src/half_angle.rs` and `piece.rs`.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the row `work/ovoid/a-boxed-ellipse-arc-beside-an-arc-takes-up-to-a-minute-to-read.md`, the module docs of `half_angle.rs` and `piece.rs` and all that the diff touches, its callers in `pose.rs`, and DESIGN's `[simple.conditioned]`, `[scalars]` and `[loud-failure]`.
- **Not findings:** that the slowest reading is not helped.

## What the change is

A certified subdivision finds where two conics meet over a box of sizes. (1) A root's bracket used to be closed until each end stood on the float beside the stretch whose sign is open; it now stops within a 64th of its way there. (2) A walk round the turn that met a refused piece used to start again to read past it; now it goes on. The danger is **a number read from the bracket as if it were the root**: an enclosure that no longer holds the truth at some member, and a decision made on it.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **First: every number taken from a bracket is still an enclosure of the truth at every member.** The body says that a root is placed at the bracket's end with the smaller residual, a touch at its middle, and that the numbers measured from there "can therefore be shifted, and not only widened". Is there a reader that takes such a place for the root (`MeetRead::Same`'s distance first, then `Order`, `PeriodRow`, `RefusedOffArc`, `CoplanarSubSide`, `TouchAlike`)? For each, is the error of the place charged, or is the decision exact at a point that is not the root? Was it so before, with a smaller error? Compute the true values at members of your own and compare. A decided answer that is false at a member is a MAJOR.
2. **The new bracket holds the old, and holds the same roots** and no other, over your own population: double and nearly double roots, roots at a piece's end and at the turn's seam, slender ellipses, tiny and large, boxes from none to wide, in each number alone and together, `Interval` and `Sym<Interval>`, ε 1e-6, 1e-9 and 1.37e-12.
3. **No decision changes**: both trees side by side, decision by decision, over your own readings. The author saw one margin within four of its own movements of the band's edge.
4. **One walk gives the same answer and record** as the restarted one, byte for byte; no refused piece that may be on the arc is passed; the work bound is counted as before.
5. **The other callers of the bisection are as they were** (`composite/walk.rs`, `gap.rs`).
6. **At `f64`, `Dual` and `Probe`** nothing moves, or say what does.
7. **A 64th**: why that, and what at a 16th or at a half? Is it principled, and is its doc true?
8. **The time**, for a few readings of yours.
9. **The tests can go red.** Mutants of your own choosing.

## How to work

- Build and test locally. Split slow commands. Local tests: `cargo nextest run --cargo-quiet --profile ci -p <crate>`; slow rows take `--ignore-default-filter`.
- Put your probes and mutants on your own report branch and never on the PR's. Do not comment on the PR.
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
