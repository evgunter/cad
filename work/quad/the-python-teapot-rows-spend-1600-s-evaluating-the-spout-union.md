---
id: the-python-teapot-rows-spend-1600-s-evaluating-the-spout-union
kind: issue
title: The Python suite's two TestTeapot rows take 1,600 s of its 1,640, evaluating the spout union on every PR
status: open
opened: 2026-12-03
priority: P3
cost: M
---


## The finding

The PR gate's `python suite (wheel + guide + north-star)` job grew from a
344 s suite step on 11-22 (961 tests, `work/green/pr-ci-latency-median-is-32-minutes.md`)
to 1,617 s on 12-03 (1000 tests, job 144051429966), so the job runs 25–51 min and
is the slowest job on 29 of 104 code PR runs. The per-test timings from
`crates/pncad-py/run_suite.py` (PR 8101, run 47067059271, job 144118406519)
put almost all of it in two rows of `crates/pncad-py/tests/test_north_star.py`'s
`TestTeapot`:

| test | seconds |
|---|---|
| `test_the_handle_join_builds_and_the_spout_join_builds_or_refuses_typed` | 1105.9 |
| `test_the_spout_is_placed_and_the_handle_is_a_tube` | 492.6 |
| the other 998 tests together | about 40 |

Both rows call `evaluate(doc)` on the whole teapot document, which evaluates the
spout ∪ vessel join; the first then also `validate()`s the joined body and reads
its pinned volume. So about 490 s is one evaluation of the document, and about
600 s more is the joined spout body's validation and volume. The numbers are at
the gate's opt-level 1 with debug assertions on (ci.yml's `python` job env).

## How it grew

The suite step, sampled off PR runs (`gh api .../jobs`, step `run the Python suite`):
230–350 s on 11-22..11-25; 450–750 s on 11-26..11-29; 1,090 s on 11-30; 1,600 s on 12-03.
This follows the spout union's frontier moving further on each step, so each
evaluation does more work before it builds or refuses:
`beda9c7b80` (11-26, lathe: refuses `SectionLoopUndecided`),
`d459bb8b48` (11-27, lathe: past the join, pinned at the volume lane),
`3d246b8fe5` (11-29, quad: a closed body on a rational wall measures; wall 3 builds),
`4d87dd2be2` and `6acef3c2af` (11-30, quad: the spout union measures between its
operands, at 1024·ε). The Rust mirror of this row,
`teapot::wall_probes_run_here::the_spout_union_measures_between_its_operands`, went
into `demos/tour/.config/nextest.toml`'s slow set in `6acef3c2af`. The Python suite
has no slow set, so its two rows pay the same cost on every PR. Not bisected
commit by commit: the timeline is sparse and the runner speed varies.

## What would fix it

- The kernel: an 8-minute evaluation of one spout union, and 10 more minutes to
  validate and measure it, is the cost of the quadrature lane on the rational
  spout wall. Related open rows: `work/perf/quadrature-setup-is-re-derived-per-round-window.md`.
  This is the fix that also helps a user.
- The tests: the two rows could share one evaluation (a `setUpClass`), which
  removes about 490 s of the 1,600 s. That is PYDOOR's file.
- The gate: a Python slow set, like nextest's `ci` filter, run at the nightly.
  That is new CI machinery (CIW / GREEN) and a design choice.

Parallel workers do not get around it. PR 8101's runner puts the two rows on
separate workers, and its gate (job 144149301811) read them at 1,404 s and 754 s,
up from 1,106 s and 493 s when they ran one after the other. The kernel already
spreads the evaluation over the runner's cores (rayon), so two evaluations at
once contend for the same 4 cores. The suite step went from 1,603 s to 1,431 s.

## Update 2026-12-03

The PR gate no longer pays this cost. PR 8115 put the two rows in the Python
suite's slow set (`@slow_set`, run when `CAD_PY_SLOW=1`), which only the
nightly's `python suite` step sets, as nextest's `ci` filter does for the Rust
mirror. The kernel cost is still open here, and the nightly still pays it.
