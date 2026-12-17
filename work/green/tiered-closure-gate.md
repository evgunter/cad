---
id: tiered-closure-gate
kind: unit
title: the PR gate tests the seeds; closure.yml tests the rest of the closure outside it
status: closed
opened: 2026-12-05
priority: P0
cost: M
branch: ciw/tiered-closure
closed: 2026-12-09
---


Ev, 2026-12-05, on the tiered-CI proposal (option D, "nonblocking ci
that isn't cancelled when the pr merges ... sounds worth trying out").

## What

- `scripts/ci-filter.py` reports `GATE_SHARDS` (the seeds plus
  test-utils on a closure, `TEST_SHARDS` on every other tier) and
  `CLOSURE_SCOPE` (the closure less the gate's packages).
- ci.yml's `test` job runs over `GATE_SHARDS`; clippy still reads the
  whole closure, so an API break in a dependent still reds the gate.
- `.github/workflows/closure.yml` runs the default-eps fast set over
  `CLOSURE_SCOPE` on the same test merge, outside `gate ok`, and is not
  cancelled by the merge. A red after the merge runs
  `scripts/closure-red.py`: a PR comment, and an issue here unless every
  failing test is already named by an open item.

The estimate it was taken on (~4–5 min off the median closure-tier PR,
~0.5–1 extra main red a day) and the history it narrows are in
`docs/CI-MINUTES-2026-08.md`, section *2026-12-05 — the gate tests the
seeds*.

## Done when

Landed, and seen firing on a closure-tier PR with the expected scope.
Re-open the decision if `closure.yml` reds on merged PRs exceed about
two a day (`closure-escapes-weekly-count`).

## Review

Single full review (claims plus style). Fable 5.2's usage limit was
exhausted at dispatch, so it ran on Opus 5.5; the change is CI tooling,
reversible in one revert. Its findings 1–7 and 10–12 are fixed in the
PR; S1 (closure.yml re-types the test job's build and wrapper steps, as
fast-set-drift.yml and probe.yml already do) and S2 (closure-red.py's
push loop is a second copy of work-status.yml's) are left as they are (S1 filed as `the-test-jobs-build-steps-are-typed-four-times`),
both held in step by `build-default-env-agrees.sh` only for the env and
the wrapper step's name.

## Closed

Landed in PR 8507 (2026-12-06). Seen firing on a closure-tier PR with
the expected scope: PR 8505's closure run 47650774502 classified
`SEEDS=editor-core,pncad-py,viewer` and `CLOSURE_SCOPE=-p pncad`, and
caught a real escape the gate could not (pncad's doctests, below). Of
the last 60 closure runs, 43 were green, 17 cancelled, none red; one
earlier run (48005364177, 2026-12-08) died in its build step with no
step reported, and filed nothing. The re-open watch stays on
`closure-escapes-weekly-count`.
