---
id: the-spline-direction-and-the-sheets-proof-land-together
kind: issue
title: PR 11070 lets a body that crosses itself pass until PR 11499 is in, so the two land together
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P0
cost: E
refs: [two-overlapping-jaws-are-proved-apart-but-for-the-bound-on-pairs]
pr: 11499
branch: censusread/spline-face-direction
---

For whoever lands them. Found while carrying both over main (EMBEDGATE,
2026-12-28); nothing was pushed to either branch.

**PR 11070 does not close the spline-floor P0 alone.** It takes an edge's
direction from its two faces, with an error, where both are analytic. Beside a
spline face it still takes the spline's own slope, and so does the proof that
holds two sheets apart along a run (`crates/topo/src/census/run_sheets.rs`,
`keep_apart`), which crosses a face's normal with the edge's slope. PR 11499
reads both faces' normals there, and no slope. Until it is in, two sheets that
overlap can be proved apart. On a body whose jaws overlap between the points a
run is read at, main refuses only for the bound on pairs
([two-overlapping-jaws-are-proved-apart-but-for-the-bound-on-pairs](two-overlapping-jaws-are-proved-apart-but-for-the-bound-on-pairs.md)),
and passes it with the bound raised to 16,384 (14,918 pairs). With 11070 and
11499 in, the proof itself refuses it at that bound.

**So the two land together**, 11070 first.

**Merged with main already**, as trials: `embedgate/11070-on-main`
(`b7fcc6e9adb`, 11070 alone) and `embedgate/11499-on-main` (`21223c2f519`, both).
The second also has two rows of ours, which are worth taking:

- `census/overlap_row.rs`: the overlapping jaws, asked of the proof with a larger
  bound through a test door. Red with the slope put back.
- in `census/ground_rows.rs`: a stretched quadric's normal turns no faster than its
  shortest radius says, with the argument at `Sheet` in `census/ground.rs`.

Run on `21223c2f519`: the gates, lint and clippy; the fast sets of `topo` (7,486)
and `sweep` (3,400), each at ε 1e-9, 1e-6 and 1.37e-12; `editor-core` and
`step-import` (4,548) at 1e-9. All pass. The slow rows were not run there.

## Done when

Both are on main.

## How it closed

PR 11499 holds PR 11070 and lands with it. Both rows of the trial are in it:
`census::overlap_row`, and `the_error_holds_the_edge_on_a_stretched_quadric` in
`census/ground_rows.rs` with its argument at `Sheet`.
