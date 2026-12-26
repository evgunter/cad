---
id: the-pr-gate-never-compiles-the-tours-probe-feature-and-a-crates-only-diff-never-compiles-its-budget-feature
kind: issue
title: A crates-only diff compiles none of demos/tour and skips its walk, and no PR job compiles the tour's probe feature
status: open
opened: 2026-12-15
priority: P3
cost: M
---


Found by TESSLIE's budget-sweep lane (PR 9366), sweeping for siblings of
the compile red it fixed.

## Measured

`demos/tour` carries two cargo features that gate code: `budget`
(`src/tessbudget.rs` and its dispatch in `src/lib.rs`) and `probe`
(`src/probe.rs`, `src/scalar.rs`, `bracket.rs`, `heatsink.rs`,
`bodies.rs`). Two main reds have come from code only one of those
features compiles, and in both the nightly found the red, not the PR gate:

- `work/tesslane/main-red-the-tess-budget-sweep-does-not-compile-since-the-tour-meshes-its-finished-body.md`:
  a `demos/tour` diff broke `--features budget`.
- `work/green/main-red-the-tours-probe-build-destructures-a-circles-private-radius.md`:
  a `crates/geom` diff broke `--features probe`.

PR 9366 adds `cargo clippy --all-targets --features budget -- -D warnings`
to `.github/workflows/ci.yml`'s `demos (tour + wild)` job. That closes the
first shape, but only for diffs that touch `demos/`, because the `demos`
filter flag (`scripts/ci-filter.py`, `touched '^demos/'`) decides
whether the job runs. Two shapes remain open:

- `--features probe` is compiled on no PR-gate job. A local
  `cargo clippy --all-targets --features probe -- -D warnings` in
  `demos/tour` was clean at 83f5637f66 and cost about 67 s on a warm
  target. That is roughly 2.5x the budget arm, because `pncad/probe`
  turns on the feature across the stack, not just in `mesh`.
- A diff under `crates/` alone does not run the demos job at all, so it
  cannot see either feature build (nor the default tour build, which is
  the existing posture in `docs/prompts/implementer-discipline.md`).

## Owed

Decide whether the probe arm earns its ~1 min on the demos job (or a
cheaper place, e.g. only when `probe.rs` or `scalar.rs` is touched), and
whether a crates diff that changes a public `pncad` signature should
pull in the tour feature checks. Or record that the nightly holds both,
as it holds the default tour build for crates-only diffs.

## Merged from a-kernel-diff-the-tour-depends-on-skips-the-tour-walk

The same gap for the walk. Both demo jobs are keyed on one flag
(`touched '^demos/'`), and `demos/tour` path-depends on nine workspace members. So a
diff to `geom`, `topo` or another of them changes what the tour builds and walks, and
skips `demos (tour + wild)` and `demos (tour walk at eps 1e-12)` unless
the tier is `all`. PR 9446 merged that way with both jobs `skipped`, and
main went red in the walk at 1e-12 and at the least ε. It also changed public
signatures that the demos build against, which nothing in CI compiled. The walk costs
some 22 minutes at release, so running it on every kernel diff is a cost decision.

Done for this half when either the demo rows run on a diff to a member that
`demos/tour` or `demos/wild` depends on (the classifier already has the member
graph), or the filter says that kernel diffs leave the walk to the nightly and
the lane template says so too.
