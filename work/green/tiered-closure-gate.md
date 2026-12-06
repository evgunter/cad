---
id: tiered-closure-gate
kind: unit
title: the PR gate tests the seeds; closure.yml tests the rest of the closure outside it
status: open
opened: 2026-12-05
priority: P0
cost: M
branch: ciw/tiered-closure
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
