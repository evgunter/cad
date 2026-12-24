---
id: a-kernel-diff-the-tour-depends-on-skips-the-tour-walk
kind: issue
title: a diff to a crate demos/tour path-depends on skips both tour-walk jobs, so a kernel change reaches main without the walk
status: closed
opened: 2026-12-19
closed: 2026-12-24
priority: P4
cost: E
---


`.github/workflows/ci.yml`'s `filter` job keys both demo rows, `demos (tour + wild)` and `demos (tour walk at eps 1e-12)` (`if: needs.filter.outputs.run_demos == 'true'`, around lines 921–974), on one flag: `flag demos "touched '^demos/'"` (around line 206). A diff touches `demos/` only when it edits the excluded demo workspaces themselves. `demos/tour` path-depends on nine workspace members (`scripts/ci-filter.py`, the allowlist comment near line 1494), so a diff to `geom`, `geom-brep`, `topo` or another of them changes what the tour builds and walks, and still skips both rows unless the classifier returns `TIER=all`. The nightly is then the walk's only gate.

That is how PR 9446 (ONEROUND `oneround/loop-stops`) merged: its runs at head `5144893c08` recorded both tour-walk jobs as `skipped` (its diff touched `crates/geom`, `crates/geom-brep`, `crates/topo`, `crates/step-import`, `crates/pncad`, `crates/sweep`, never `demos/`), and main went red in the walk at ε 1e-12 and at the least ε (`work/oneround/the-tours-loop-to-bulb-union-refuses-since-the-loop-stops-landed.md`). The same PR changed public signatures the demos build against (`geom::NurbsSurface::project`, `geom_brep::NurbsLaneOf::surface_foot`); the lane built and linted the demos by hand, and nothing in CI did.

The filter's own comments treat the demo rows as "keyed on the diff directly" and leave the rest to the nightly. The walk costs about 22 minutes at release, so running it on every kernel diff is a cost decision; the gap is that the decision is implicit.

Done when: either the demo rows also run when a diff touches a member `demos/tour` (or `demos/wild`) path-depends on (the classifier already derives seeds from the member graph), or the filter states that kernel diffs leave the walk to the nightly, and the lane template says so where an implementer reads what CI covers.

## Closed (2026-12-24, tracker clean-up): merged into `the-pr-gate-never-compiles-the-tours-probe-feature-and-a-crates-only-diff-never-compiles-its-budget-feature`

One decision settles both: what of `demos/tour` a crates-only diff compiles or walks on the PR gate.
