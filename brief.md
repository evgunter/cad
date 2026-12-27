You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11952 (draft), branch `ovoid/plane-instance`, base main.
- **Frozen head: `4c15adccdee4926550e3e444995cb4ed21621429`.** Check it out by hash. The change is `git diff dab1a49bef65..4c15adccdee4`: some 100 lines of source in `crates/geom/src/curves/one_foot.rs` and 140 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the row `work/scalar/a-moving-foots-bracket-is-found-by-trying-every-width-from-one-unit-up.md` (the spec), all of `one_foot.rs` and its rows, `geom-core`'s `k_stats.rs` on `prove`, `detached` and `splice_superseded`, audit row F55 in `docs/predicate-dimension-audit.md`, and DESIGN's `[simple.conditioned]`, `[scalars]`, `[intrinsic.contingent]` and `[loud-failure]`.
- **Not findings:** what the body lists under "Not cured"; the row that it files.

## What the change is

`one_foot` finds the foot of a point on a curve. At a scalar that carries an enclosure, it proves a bracket: two parameters between which the foot's residual changes sign at every member of the box. It wants the narrowest of widths that double from a unit in the last place. It tried them from the narrowest up; it now starts at the width that the residual asks for (`first_widening`), goes down while a narrower one is proved, and up where that one is not. Its callers are all over the kernel: distances, projections, the census, sketches, sections. The dangers: **a bracket that holds no foot, or another foot than before**; a wider bracket than before, whose reach decides something downstream; a refusal where there was an answer; a record (the verdict log, which a guided run replays, and the K samples) that differs, or that depends on where the search began.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The same bracket as the search it replaces**, over a population that you draw yourself, both searches side by side: lines, circles, ellipses (slender ones), NURBS of high degree and with near-cusps, tight bends; points near a centre of curvature, on the curve, far off; feet at and beside a held end; boxes from none to wide, in the point, in the curve and in both; at `Interval`, `Sym<Interval>` and any other scalar that proves; at ε 1e-6, 1e-9 and 1.37e-12. The author compared only what the suites ask for. Where they differ: is the new answer still right, and what does a caller make of the difference?
2. **The three ways in which the two could differ** (the body) are all, and each costs only what the body says. Can you build an input for each? For the third, a refusal where there was a bracket: does any caller turn that into a wrong answer rather than a refusal?
3. **`first_widening` only chooses the start.** Nothing of its number reaches an answer, a record or a decision. What does it do for a zero, infinite or NaN slope or residual, and for `t` at 0 and at 1e6?
4. **`end_open`**: a held end is asked once. The proof that it makes is off the record, and no foot is lost whose bracket a wider width would have proved.
5. **The record**: the verdict log and the splices of superseded readings are the same for a free and a guided run, or differ only in what was superseded; the K stream does not move (it runs at `Probe`, by the author's reading: check it by running).
6. **At `f64`, `Dual` and `Probe`** nothing moved.
7. **Work**: is there an input for which the new search does more than the old? Find the worst.
8. **The tests can go red.** Mutants of your own choosing.
9. The body's tables, for one case of yours.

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
