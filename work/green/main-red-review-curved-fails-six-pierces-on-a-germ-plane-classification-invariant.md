---
id: main-red-review-curved-fails-six-pierces-on-a-germ-plane-classification-invariant
kind: issue
title: Main red: review_curved fails six legs (r=0.05, c=-0.05, θ=1e-4) on the ClassificationInvariant that a closed edge along a germ lies in its face's plane, a class its known-failure filter does not name
status: closed
opened: 2026-12-04
priority: P0
cost: E
closed: 2026-12-05
branch: green/sweep-pins
---

## Finding

Found by PR 8152's review (`embedchart/nodes-union-repin`), and
reproduced here on 2026-12-04 at main `eb01dbd026`, which that branch
holds. The branch changes no source the row reads. Run with the dev
profile at opt-level 1, default ε:
`sweep::all review_arm_vs_reach_probes::review_curved` fails in
`report` ("6 failures", `review_arm_vs_reach_probes.rs:179`).

The six are `r=0.05 c=-0.05`, with `lb` 0.04 and 0.4, `θ=0.0001`, and
`A ∪ B`, `B ∖ A`, `B ∩ A` for each `lb`. Each is `ERR
ClassificationInvariant { what: "a closed edge along a germ lies in the
plane of the face the germ runs in, …" }`, raised in
`topo::boolean::sectors` (`sectors.rs` ~1567). The row's `known`
filter (`main || srec || shared || coarse`) names no such invariant.

Not traced. A `ClassificationInvariant` is the kernel's own consistency
check, so a real violation is a defect, not a refusal. Owed: bisect the
merge that turned it, then decide whether it is a classification defect
or a filter gap. It is distinct from
`review-curved-accepts-an-invariant-refusal-at-any-pose` (the
`srecledges` clause) and from the closed 1e-6 row
`main-red-seven-sweep-and-topo-rows-red-at-1e-6-since-11-17`.

## Closed

Bisected to PR 7920 ("splice: one end rule for every lane", first-parent
merge `12307984c5`). With `probe.yml` at default ε it is green at
`812856d81c` (run 47581732067) and red at `12307984c5` (run
47582306633). At ε 1e-6 the same invariant stops twelve legs: the poses
the P2 row lists as filed known under `srecledges` (green at
`812856d81c`, run 47583410948; red at `12307984c5`, run 47582858137).

Pinned by GREEN's `green/sweep-pins` with `test_utils::pinned_red`, at
exactly those legs per ε (`GERM_PLANE_LEGS`). Any other failure, a
pinned leg that stops refusing, or a germ-plane refusal at an unlisted
pose reds the row. The `known` filter is unchanged. The fix is SPLICE's
P0 `review-curved-refuses-the-germ-plane-invariant-since-7920`.
