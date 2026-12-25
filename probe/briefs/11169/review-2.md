You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11169, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them.

**The setting.** The kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Sym<Interval>`), and a leaf certifies only where both leave the same record of decisions and the box leaves nothing undecided. A foot of a point on a curve is found by a search, and of two feet the nearer is kept by a pick that is NOT on the record (`steer`, ledger row F32). `OnCarrier::On` hands on the foot's parameter with a reach: how far along the curve a member's own foot may stand from it. On main a tie keeps the foot in hand, with a reach over its own place alone, though a member may keep the other. This PR makes the kept foot's reach hold the other's place as well.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- In `crates/geom/src/curves/on_carrier.rs`: `Foot` whole (`least`, `nearer`, `standing_for`, `reach`, `reach_over`, `not_passed_by`, `on_carrier`, `placed`, `read_gap`, `gap_reading`), `Own`, `ReadBy`, `Held`, `Attempt` and its `then`, `foot_held`, `held`, `settle`, `search_foot`, `read_bound`, `restart`, `closes_after`, `way_between`, `past`, `zero_at_every_member`, `one_member`. Then `curves/one_foot.rs`, `carrier_speed.rs`, and `Reach` in `crates/geom-core/src/solved.rs`.
- Every caller of `Foot::least`, and every reader of a foot's `t`, `gap`, `nearest` or reach, in geom-brep, topo, sweep and editor-core.
- `steer`, `Pick` and `one_sided` in `crates/geom-core/src/k_stats.rs`; `Real::WITNESS` in `real.rs`; rows F32, F55, F81, F85 and F92 of `docs/predicate-dimension-audit.md`; `docs/ERROR-DESIGN.md`, E6 and E12.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11169 --jq .body`, `gh api repos/evgunter/cad/issues/11169/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Where a box says On at a foot, every member's own foot lies within the reach that it hands on.** Take each way that a member can end at another foot than the box's: the pick between two feet; an end of the held interval that the box leaves open; a search that settles over the members and not over the box. Then look for a way that the PR does not name. `settle` weighs an admitted foot against its seed: go through its four arms. The clamp of the seed into the interval, and `branch_near`, choose too.
2. **`reach_over`'s bound is a bound.** The way is `carrier_speed::length_hi`, over the shorter side where the curve closes. Look at: what `length_hi` bounds where its two ends are wide or overlap; a rational spline; a held interval shorter than the turn, where the shorter way round may leave it; a clamped spline whose ends coincide over the box and at no member, or at the members and not over the box (`closes_after`); a chain of three ties in every order; a foot whose reach is `None`.
3. **`own: None` closes every arm that rests on the reach.** A reach that bounds nothing must make each reader refuse or go on. Does any reader ignore the reach, take a `min` with it, or read On from the gap alone? What does `nearest()` hand out?
4. **Off never rests on the kept foot**, and no reader takes "not on at that foot" for "off".
5. **No `f64` answer moves**, and none can: `T::WITNESS` is asked and not the value. What of the scalars that are neither `f64` nor a box (a dual, `Sym<f64>`, a counting scalar)?
6. **What it loses.** Which boxes that were On, and true at every member, are open now? The body gives one count, on hairpins. Look for an everyday curve (a closed spline, an ellipse, a spline's end that is another's start) where a tie at one place is not told as one, so that On is lost at every size of box. A pose that never certifies again however small the leaf is a MAJOR.
7. **The bound's walk still answers after a tie (`OnRestarted`).** Is its parameter one that every member lies within reach of?
8. **The rows can fail**: two or three mutants that the body does not list.

9. **The bounds of `Own` hold of every member**, through any fold: of three and four feet, from the left and the right, of feet that stand for others already, and with an end that some members alone read (`ReadBy::Some`). `least` less `by` and `most` and `by` are bounds on the gap of the foot that a member KEEPS, and not on its least gap.

## What an earlier review found, and what was done

Confirm each cure, or show that it is none:

- **M1 (MAJOR): a tie followed by a decided pick dropped the tie's reach.** Branches at 0, 6e-10 and 3e-10 folded in that order: the box was on at the third alone, with a member on at the second. Now `Own` goes through the fold.
- **M2 (MAJOR): a closed clamped spline that moves with its point was no longer on at its join, at any size of box**, since the closure was read off the numbers. Now it is a proof on the two ends that hears a zero in the expressions. At plain `Interval`, without a symbolic zero, On is still lost there; the author says so.
- **m1: a search over a box starts at one place** (the middle of a wide seed, a conic's own angle), and a member's start can lead to the other branch. main does the same. NOT cured: a row with its numbers.
- **m2: five of six mutants lived.** The rows are said to redden each now; the one guard that no pose reddened is gone.
- **n1: an end that some members alone search from.** Was a real wrong On; now has a row.
- **n2: `passes_nearest` hands on a gap with no reach.** A tracker row, P3.
- Style: one bound on a length (`length_hi`), one home for "closes", a widened foot told from a found one by its type, F32's text, an enum for a bare flag.

**Not to report again**: m1 and n2 above, unless their rows say something false; conflicts with main in `docs/predicate-dimension-audit.md` (I resolve them at the merge); the counts that the body calls "running" or "queued".

**Weigh in the style lane:** Q1 (does `Own` say anything that `Held` or the foot's own `gap` says too?), Q2 (what could a type still carry: `own: None` beside a `Held` that admits; `by` beside `reach`?), Q3, Q5 (rows F32 and F55 of the ledger against what the code does), Q6 (the mechanism against its gain: is there a smaller form that keeps claims 1 and 9?), Q7.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt, box against members and head against main, on curves and folds that the author's draws do not contain (theirs: cubic zigzags of two to four branches about as narrow as the zero, rational hairpins, flat closed loops, narrow ellipses); written poses for what you doubt; the mutants. Don't run whole suites: the fast sets of geom to editor-core are green on this head (20,728 tests).
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/tied-feet-2` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- the rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the rows pin the real contract?); honesty of docs and comments;
- deviations from the PR's own body, reported or silent;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
