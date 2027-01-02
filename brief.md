You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix. You are its only reviewer.

- PR: https://github.com/evgunter/cad/pull/12453 (draft), branch `ovoid/spheroid-measure`, base main.
- **Frozen head: `651cfbf8bd8a47e7fa4b83d128e09ad1c415930c`.** Check it out by hash. The change is `git diff 34abbac72398..651cfbf8bd8a`: some 550 lines of source and 300 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the row `work/scalar/a-bound-left-out-has-no-rate-in-a-duals-enclosure.md`, `crates/geom-core/src/rests.rs`, `props/curved/spheroid/carried.rs`, `spheroid.rs`, `cone_shape.rs` where they call `left_out`, and DESIGN's `[scalars]` and `[simple.conditioned]`, with `docs/DUAL-DESIGN.md` DL1 and DL5.2.
- **Not findings:** the cone's rate being unbounded (its own row); what the spheroid's edge rule misses (its P3 row); a sphere face's own value; rounding at `f64`, which by `[simple.conditioned]` nothing charges.

## What the change is

A face's area and volume come from a rule along its edges, and the rule charges a bound for what it cannot evaluate. At a dual over an enclosure (`Dual<Interval>`) the value carried that bound and the rate carried none, so a rate's enclosure could miss the truth. Now each caller says on what numbers the remainder rests and how steeply, and the dual adds `±slope·rate` for each. The danger is **a rate's enclosure that leaves out the true rate**: a slope that is not a bound over the whole box, or a number that the list leaves out.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The derivation in `Stretch::strip_rests` is right.** Derive it yourself before you read theirs. Five of its terms (the circle's, the axis's, the ratio's, the span's and the anchor's) have no row that goes red without them, so your derivation is the only check. For each, can you build a face where it alone decides? Is every quantity that moves the strip on the list, and every slope a bound over the box, where the remainder is zero at the value too?
2. **No rate misses the truth.** Your own population against a reference of your own (high precision or a differenced closed form): faces with holes, whole faces, slender and flat (1e-4 to 1e4), small and large, turned and moved far off; edges on, just off and far off; seeds that move each number alone, together, and with cancelling rates; values over a box too, and not only at a point.
3. **The joins and the mean stretch's tail** (`Stretch::join`, `mean_of`): the same questions. And `read_by`, whose bound is said never to reach a rate.
4. **No other caller of `left_out` is silent.** Search the whole workspace on main as it is now too. An `unbounded` in a list that should not be there makes a rate useless: is any?
5. **The values did not move**, at any scalar, bit for bit, and `f64`, `Interval`, `Dual64`, `Sym` and `Probe` read what they read before.
6. **The widening is what the body says**, and the loosened test limit (1e-7 to 2e-5 at ratios 0.01 and 100) is honest. Is there a cheap tighter bound that the author missed?
7. **The cone**: the claim that it missed, for one case of yours, and that every rate that goes through those arms is now the whole line, or right.
8. **DESIGN and DUAL-DESIGN's edits** say what the code does and decide nothing new.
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
