You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10480 (draft), branch `ovoid/ellipse-to`, stacked on `ovoid/ellipse-segment` (PR 10355).
- **Frozen head: `8355b69054`.** Check it out by hash. This unit alone is `git diff 05516d44d..8355b69054`. PR 10355 has its own reviewer: what it stores, validates and refuses is not yours, unless this unit uses it wrongly.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, `docs/PATHS-DESIGN.md` (§2 "The binding lattice" and "Legs", §3, §4), `crates/profile/README.md` "The refusal envelope", and DESIGN's `[verdicts]`, `[loud-failure]` and `[one-way]`. The spec is `work/ovoid/ellipse-to-draws-the-stretched-circle-from-a-point-tip.md`.
- **Settled since the spec was written, so not findings.** The checked leg from a bound direction (`.tangent().ellipse_to(..)`) was asked for by the dispatcher, after PR 8631, which moved PATHS-DESIGN to allow a self-aiming leg there. A stretch near 1 is to be stored as a circle's arc and not refused (PR 10422, approved); a later unit does it. A whole ellipse in one step is a verb of its own (PR 10432, approved), and a later unit too.

## What the change is

A sketch can now draw an arc of an ellipse, with one new step: the circle about `c` through the tip, stretched by `factor` along `along`, ending at `p`. It works in Rust, in a saved document, in the viewer and in Python. A loop that holds one with any other leg still refuses at validation, by name. The dangers: a leg that draws another ellipse, or the other way round it, than its data say; a smooth joint that is accepted and is not smooth; and a saved document that comes back different.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The leg drawn is the one the data say.** Against an oracle of your own: random `c`, `along`, `factor` (0.01 to 100), both windings, sweeps from very short to nearly whole, centres far from the origin, ε 1e-6, 1e-9 and 1e-12, in `f64`, `Interval` and `Sym`. Check the ends, the points between, the sense, the sweep, and which semi-axis is which.
2. **`p` is checked in metres and never moved.** How far off may `p` be, at the flat side, at the sharp end, at 1000:1 and on a very short leg? Does one off by a little more than ε always refuse, one on it never, and do both readings in the refusal say what is true?
3. **The checked departure is right.** The lever is the ellipse arc's own at the tip. A direction off by just more than the band, and by just less; one off by a right angle, reversed, or bound by each of `.tangent()`, `.cusp()`, `.turn`, `.angle` and `.toward`. Is a joint that it accepts smooth to validation as well, and one that validation reads as smooth accepted here? Are the two readings one function, or two that can disagree?
4. **`arc_to`, `arc_onto` and `line_to` are untouched**, and so is every loop that was drawn before: no moved verdict, message, golden or `k_stats` record.
5. **Each refusal is true, and its recourse works.** Follow every recourse in the PR's table and see whether it draws.
6. **The lift is a round trip.** Draw, lift, replay: is the loop the same, bit for bit where the `Center` lift is? Both windings, both starts, a loop that was reversed or mapped, smooth joints on either side, two halves of an ellipse, and a very short leg after a bound direction. Can a loop that validates lift to a program that refuses?
7. **A saved document comes back the same**, and one written before this change reads as before. Dimensions that drive `factor`, `c` or `p` do so, over a range as well (`Interval`).
8. **The declared shapes draw**: each row of "What can be written", by your own numbers and not theirs.
9. **No site was missed.** Repeat the author's sweep with your own method. It must see a pattern split across lines, a helper that answers for a kind, a glob import and a `_` arm. Drive the step through every public door that takes a program or a path: the viewer's forms (each of the five fields, an empty one, a wrong one), hover and pick, Python, `trace`, `lift`, a path sweep, an open path.
10. **The fault found and fixed here** (`a_tangent_close_on_an_ellipse_is_two_carriers`) has no sibling: any other walk that takes the first curved piece for a circle's arc.
11. **Python's types and the stub agree** with what runs, the refusals included.
12. **The rows can go red.** Run mutants of your own choosing: the winding, the pull-back's direction, which axis is `along`, the lever, the off-ellipse length, and the lift's `.tangent()`.
13. **The departures from the row that the PR lists are sound**, and there are no others.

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
