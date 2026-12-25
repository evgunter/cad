You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11017, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Many readers name a point of a closed curve by its parameter. `Period::near` names it on the copy nearest a reference. Two copies name one point, so a choice between them is no decision and stays off the kernel's record. A difference of two names, though, is the run between the points only where it is shorter than half a turn. A box of parameters is certified as a whole, for every member of it, so a box that stands astride half a turn could hand on the run one way round where a member has the other, with nothing on the record to say so. This PR gives such readers their own doors: `Period::step` (the shorter way round) and `Period::beside` (where it ends). At a point they are `near`'s own bits. Over a box not decided short of half a turn they hold both ways round, so that whatever is decided on them escalates.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-core/src/period.rs` whole; `Pick`, `respell`, `steer` in `crates/geom-core/src/k_stats.rs`; `Curve3::param_near` and `param_beside` in `crates/geom/src/curves.rs`; `crates/geom/src/azimuth.rs`.
- F31 in `docs/predicate-dimension-audit.md`.
- Every site in the diff, with the function around it and its callers.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11017 --jq .body`, `gh api repos/evgunter/cad/issues/11017/comments`), and the row that it closes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **`step` and `beside` enclose what they return at every member**, over any box of `from` and of `to`, however wide, at `Interval` and at `Sym<Interval>`, also where both are boxes, where `from` is not near zero, and where the two are correlated. And they are no wider than they need be short of half a turn.
2. **At a point nothing moves**: bit for bit `near`, NaN, infinities and exact ties included. No `f64` answer of the kernel moves.
3. **Every site takes the SHORTER way round by its meaning.** A run that goes one way from a start (into an edge, along a sweep) is not a step however short it usually is: `Period::run_from`, or a name within a span, is its reading. Go through the sites one by one and ask it. I found one such at an earlier head, `shell.rs` `re_anchored`.
4. **No box that certified loses its answer.** An exact half turn (a slot's cap, half a cylinder) is a tie at every member. A site that takes both ways round there refuses for ever what it answered. The body counts the hulls taken by site: check the count's method.
5. **A hull handed on is safe with each consumer.** Not only a margin decided on it: a `min`, a `max`, a `select_le_zero`, an iteration count, a midpoint, a stored span. Find a consumer for which "both ways round" reads as one plausible answer and not as undecided.
6. **The sweep is whole.** The reads left on `near` and `param_near` only name a point or seed a search. Find one that takes a difference, an extent, an order or a middle of two names.
7. **`stretch_between` says what `along` said**, and the box astride the middle's antipode is undecided and nothing else is.
8. **The rows go red** for what their docs say.

**Weigh in the style lane:** Q1 (four doors on `Period` now, `near`, `step`, `beside`, `run_from` and its kin: does each have one meaning, and can a reader tell which to take; `param_near` and `param_beside`), Q2 (site comments that argue for a premise), Q4 (whoever still relies on "well short of half a turn"), Q5 (F31's text and the four kinds of pick).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; a probe in `geom-core` or `geom` that draws boxes against members for claims 1 and 2; one body or function poses for claims 3 to 5 where the reading leaves a doubt; the mutants that you find worth it. Don't run whole suites: the author runs them on this head.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/extents` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
