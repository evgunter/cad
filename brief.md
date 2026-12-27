You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11769 (draft), base main.
- **Frozen head: `fa42f40839dff56bfd9c2efeff3cbc2dfbf2aabd`.** Check it out by hash. **The change alone is `git diff $(git merge-base origin/main fa42f40839dff56bfd9c2efeff3cbc2dfbf2aabd)..fa42f40839dff56bfd9c2efeff3cbc2dfbf2aabd`**: about 130 lines of `crates/geom-brep/src/curve_pair*`, its rows, one row in `crates/profile`, two tracker files.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the module docs of `curve_pair.rs`, `curve_pair/pose.rs` ("The spans' ends", the gap's lower bound) and `curve_pair/span.rs`, clause C5 of the design page of `geom-brep`, and DESIGN's `[simple.conditioned]`, `[scalars]`, `[topology.census]` and `[loud-failure]`. The spec is `work/ovoid/a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open.md`.
- **Not findings:** a line that crosses an arc at every member of its box is still undecided (filed as `a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes`; its text IS yours to review); the two `arc_held_rows` that are red on main at ε 1e-6 and 1.37e-12.

## What the change is

`curve_pair` finds where two spans of curves meet. It first offers each span's ends as candidates. Each was read against both spans, its own included. Over a box of inputs a point is as far from itself as the box is wide, so that reading was undecided for every box wider than about ε, though the end is on its own span by being its end. Now an end carries its name and is read on the other span only; on its own it is that end, or the start where the span all but closes. The dangers: an end that is now taken as a meeting, or as the wrong end, where it was not; a meeting named twice or not at all; a refusal lost that was true; and an answer at `f64` that moved.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **At `f64` no answer, name of an end, order or record moved**, for any pair that a closed form reads (line, circle, ellipse; one plane or not; either order; endless spans; arcs that all but close). Compare with the base over a population of your own, with ends placed 0 to 20 ε from the other span, chords of 0 to 20 ε, and at ε 1e-6, 1e-9 and 1.37e-12. Where something moved, say which is right.
2. **Over a box (`Interval`), and at `Dual` and `Sym`, every answer holds at every member.** An answer that the base refused and this gives must be the answer of each member, the ends' names included. Sample members of your own, corners of the box included.
3. **The one expectation that changed is right**: a line that ends at an arc's end across a gap known only to be 1.2 to 12 ε wide is now one meeting, and was refused. Is there a member of that box where it is no meeting, or where the arc's two ends have the names exchanged?
4. **The stop is the start only where the chord reads zero**, and an undecided chord "stays on the record". Does whoever reads the answer see it, or can a caller take the name `Stop` as decided? Can the two ends of an arc that all but closes now give two meetings where there is one, or one where there are two?
5. **No reader leans on what the end's own reading used to refuse.** Follow the callers (`meet`, `pose`, the census, `profile`'s validation, the blends) and find one that a box used to stop there and that now goes on to an answer that does not hold.
6. **`vertices`** (the ends that the caller names as shared) still leaves out all and only those ends, in either order.
7. **The spline walk is untouched**, and nothing is now read by two rules that disagree where a closed form and the walk read the same pair.
8. **The filed row** is right about what the gap backs, and the way it proposes charges no rounding and could work. Say what would break it.
9. **The tests can go red.** Mutants of your own choosing, beside the four of the body.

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
