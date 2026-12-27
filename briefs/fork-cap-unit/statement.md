# What a limit on work counts

A design question for `docs/prompts/designer.md`. The statement is a hypothesis: check it.

## What needs deciding

The kernel's searches each stop at a cap, a constant number of that search's own steps.
A reached cap is a typed refusal, and a caller may state one factor that multiplies every
cap. Ev (PR 11000, 2026-12-26) would keep the caps, and asks:

> can we at least estimate how long each step will take? if we can make the cap sort of
> correspond to time at least in an order of magnitude sort of way, then it would simplify
> things

The measurement says that the steps counted today do not, and that another count would.
**Decide what the caps should count, if anything changes at all, and what that makes of
the open question on PR 11000**: whether each question keeps a cap of its own, or the
questions of one operation may draw on one shared amount.

The second belongs here because two of the four reasons given on PR 11000 against a shared
amount rest on today's counts: that a count of steps says little about seconds, and that
the caps count in unlike units. Weigh that question afresh. It was weighed once, and
nothing in that weighing binds you.

## Facts

From `stepcost/REPORT.md` and `caps.md` on `origin/scalar/what-a-step-costs` (read both).

- **Today's steps.** For 33 of 78 searches a step's time varies more than ten times from
  p10 to p90. The whole of a cap, at the median step, is from 5.6 µs to 5 minutes.
- **Interval operations and margins, each at a weight**, bring p90/p10 of the time foretold
  to 2.4, 4.9 and 2.2 in three suites, and to 4.8 in the demo tour with weights that never
  saw it. For questions of 0.1 s and more, interval operations alone give 1.5 to 2.8.
  Symbolic operations and allocations as well bring all four suites to about 2. The weights
  move by suite, and a few searches stay outside.
- **`f64` arithmetic cannot be counted where it happens**: its operators are std's.
- **Such a count depends on history.** The kernel keeps some results by thread and some on
  curves and surfaces, so a question may find work already done: 0 operations warm against
  14 million cold, at the most. Today's steps and endings do not depend on it, in 3.27
  million questions. With each hit charged what its entry's first computation counted, the
  count is the same warm and cold in all but 8 of 48,136 questions, but a question that
  reads one entry often pays each time: 2.2 times the work over one suite, 28 times in its
  heaviest body.
- **Work that no cap counts**: `work/scalar/some-work-inside-the-searches-is-counted-by-no-cap.md`.
  The volume's first reading of each face is uncapped by a ruling of Ev's (PR 9813).

## Where to look

- `docs/DESIGN.md`: `[failure]`, `[determinism]`, `[tolerance.recourse]`, `[simple]`.
- PR 11000, its body, comments and diff; PR 10010 (the factor); PR 7101 (one amount for a
  body's embedding check); PR 9813.
- `scripts/gates/work-bound-says-what-it-is.sh` and the constants it marks `cap`.
- `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`;
  `work/quad/the-kernel-question-constant-is-uncalibrated-over-the-slow-set-and-the-tour.md`;
  `work/vseam/the-viewer-cannot-allow-more-work.md`.
- The memos: `crates/geom-brep/src/memo.rs` and the readings held on curves and surfaces.
  Threads: `par_map`.

## What to deliver

The report that `designer.md` §5 asks for, 150 lines at most, readable without the
measurement's own words ("warm", "margin", "charged" and the like want a definition).

## Correction to the facts, 2026-12-27 07:03Z

The memo figures for `sweep` were taken over the wrong set of questions. For "all but 8 of
48,136" read all but 6 of 20,115. For "2.2 times the work over one suite" read 2.5. The
largest overcharge of one question is 34 times; the 28 of the heaviest body stands, and so
does each conclusion. The 3.27 million questions that agree today take in those inside
others; under no other, there are 1.04 million, and they agree too.
