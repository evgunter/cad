---
id: a-split-names-the-axis-its-failed-reading-needs-halved-where-a-cell-holds-two-opposite-zero-sides
kind: unit
title: A split names the chart axis its failed reading needs halved where a cell holds two opposite zero sides, and the walk halves that axis before its metric proxies
status: open
opened: 2026-12-10
priority: P1
cost: M
---

## The unit

Weighed by two designers (2026-12-10; draws and first reports on
`analysis/design-fork/a-cone-sliver-between-two-zero-rulings`), who converged:
the walk (`crates/topo/src/clearance.rs`, `split_by` / `split_axis`) picks the
axis to halve from proxies (metres at the cell centre, `TURN_FLOOR`, the
collapse rule at an apex) for a quantity only the failing reading knows. The
reading drops it: `Unpresented::Local` says "a smaller cell may" but not smaller
in what, and `Outcome::Split { refine }` names a side only.

**This unit:** a split carries what it wants, the side that failed and, where the
reading knows it, the chart axis to halve, as one value (so an axis with no side
cannot be written). `zero_of`'s last arm, two zero sides opposite on one axis,
names that axis; no other `Local` site names one yet. `split_by` honours a named
axis before the proxies, which stay as the default. Soundness is untouched: an
axis decides nothing but cost.

**Measured by the designers** (a probe-only hack, hosted, f64, on PR 8840's tree,
branch `embedcone/fork-sliver-80c2a6-z`, run 48475564166): S's `Budget(Pairs)`
exit is removed (`r1_apex_down`'s four asks then stop at shape A's exit), and
nothing regressed on a 15-test sample, `LEAN`'s guard rows included.
`r1_a_cone_on_a_cylinder` 1 → 0, `r1_other_half_angles` 22 → 16,
`r1_partial_windows` 66 → 58, the wedge 1 → 0.

**Rows it should close or move:** EMBEDWALK's
`work/embedwalk/a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length.md`
(P1: the same arm of `zero_of`, its own "where a fix would go" is this) and the
common-cause bullet of
`work/embedwalk/a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget.md`
(P0); and shape S of
`the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex`.
`TURN_FLOOR` stays: with it off the sample's unhinted splits rose 542k → 824k.

**Not this unit:** the straddling-rate ground
(`a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps`).
