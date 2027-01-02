---
id: a-piece-that-a-cut-leaves-reads-a-nan-margin-at-its-turning-corner-at-1e-6-since-pr-12204
kind: issue
title: Since PR 12204 a strut that turns twice reads a NaN margin where its corner turns, at 1e-6
status: open
opened: 2026-12-31
priority: P2
cost: M
---



## What

LOFTMATCH's PR 12204 (`5073332890c`, "Two turns of a loft's edge closer than a thousandth of it are found") turned `a_lofts_turns_against_its_slices::a_piece_that_a_cut_leaves_does_not_turn` red at ε 1e-6 in the 12-30 nightly. It passes at the merge's first parent `18a30f077fc` and fails at the merge (GREEN lane B, round 16, bisected locally over the 264 merges between the 12-29 and 12-30 nightlies). It reads the same on main `2c3afab539c`.

The strut turns twice, once 1.3/1024 along it, and the row asks for three pieces. At 1e-6 the corner's read refuses on a margin that is not a number:

```text
whether two walls between loft sections 1 and 2 lie flat where the corner between them turns from convex to concave is undecided: margin is invalid (NaN or a refused enclosure) against the ambiguity band (1e-6, 9.999999999999999e-6)
```

A NaN margin is no reading of the geometry, so this is likely a fault in the new turn finder's arithmetic on the piece that the second turn's cut leaves, not a pose in band. The row is pinned at that reading at 1e-6 (`crates/sweep/tests/a_lofts_turns_against_its_slices.rs`, `a_piece_that_a_cut_leaves_does_not_turn`); the default and least ε pass.

## Done when

The corner reads a finite margin at 1e-6 and the strut is in three pieces, and the pin comes out.

```sh
CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact a_lofts_turns_against_its_slices::a_piece_that_a_cut_leaves_does_not_turn
```
