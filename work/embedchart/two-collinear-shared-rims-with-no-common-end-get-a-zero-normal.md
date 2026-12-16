---
id: two-collinear-shared-rims-with-no-common-end-get-a-zero-normal
kind: issue
title: planes_through's parallel arm builds n = d × (p − q) for two shared line rims on one line with no common end, which is zero
status: open
opened: 2026-12-14
priority: P3
cost: C
---

## Finding

Found by the sweep of `embedchart/collinear-chain` (separators built from two line directions).

- `planes_through` (`crates/topo/src/injective.rs`), the arm "through two parallel line edges": `n = d × (p − q)`, `q` a point of the first, `p` of the second.
- Where the two rims are on one line with no common end (a gap between them in one cell), `p − q` is along `d` and `n` is zero, so the plane parts nothing. This is the same defect the chain arm fixes for rims meeting end to end.
- The chain arm (`chained`) does not take this case, so the parallel arm's half-tube reading of two distinct parallel lines is unchanged.
- No witness reaches it: the measured refusals all have their collinear rims meeting at a cut.
- Fix when a witness appears: the chain arm's plane through the first rim's line, for rims all on one stored line (`one_stored_line`) whether or not they meet.

