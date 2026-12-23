---
id: main-red-three-corpus-placements-bits-moved-between-2370d1df-and-819bd42a
kind: issue
title: Main red: edit_placement_corpus_bits (and intent_s2_c_world's hollow_tube_ring product) places hollow_tube_ring 14, axis_projection 53 and revolves_on_one_axis 69 by unpinned bits, moved between 2370d1df and 819bd42a
status: closed
opened: 2026-12-20
closed: 2026-12-22
pr: 9840
priority: P1
cost: E
---


Found by the implementer lane taking the review's folds on PR 9624
(`msolve/one-slides-span-decision`), whose branch shows the same red.

## What

`crates/editor-core/tests/edit_placement_corpus_bits.rs` (in the `all` binary),
`every_corpus_placement_places_its_body_by_the_pinned_bits` (slow set),
is red on main for three placements no row names:

| document | node | computed | pinned |
|---|---|---|---|
| `hollow_tube_ring` | 14 | `0x9968a61c2c469842` | `0x8b217b2f615476e6` |
| `axis_projection` | 53 | `0x6fd065ed5992c7d0` | `0x2b7f3260d977f7d0` |
| `revolves_on_one_axis` | 69 | `0xd6e7211bf41fe6d8` | `0x9adda604796f1eb8` |

Every other row of the table matches its pin.

The same nightly is red on one more row over one of these documents,
likely the same move: `crates/editor-core/tests/intent_s2_c_world.rs`,
`the_migrated_world_is_the_pre_c_product`, "hollow_tube_ring: the
product moved", computed `b8e8849b597af7a1/16` against pinned
`1db62df6ebe2507d/16` (run 50448586029, job 155702210738, shard 1of3;
identically on `msolve/one-slides-span-decision`). The open rows naming
that test (`main-red-the-corpus-readers-left-red-by-path-sweeps`) name
another of its failures, not this one.

- Red: nightly run 50448586029 on main at `819bd42a26` (2026-12-19), job
  155702210756, `full suite (eps default, shard 2of3)`; identically on
  `msolve/one-slides-span-decision`.
- Green: nightly run 49857756573 on main at `2370d1df84` (2026-12-16),
  where the row passes (30 s).
- The nightlies between built nothing for the full suite (run
  50231795263's archive build failed), and run 50585610945 at
  `3cee88e99a` was still running when this was filed.

So the move landed in the 177 first-parent merges `2370d1df84..819bd42a26`;
those touching `editor-core`, `geom-core` or `topo` source are mostly
`oneround/*`, `sectcone/*`, `embedchart/*` and `census/*` merges (PR 9446,
9032, 9015, 9012, 9413, 8333, …). None is traced.

## Owed

Find the merge that moved the three bits (a probe of
`edit_placement_corpus_bits` across the range), decide whether the new
placements are right, and re-pin or fix the kernel; say in the PR what
moved and why.

## Closed (GREEN, lane C, `green/corpus-placement-bits`, PR 9840, 2026-12-22): re-blessed, PR 9413 explains it

Bisected over the 50 merges of `2370d1df84..819bd42a26` that touch crate source. Hosted probes read both rows green at the 10th, 20th, 30th and 40th of them. Locally (test profile, opt-level 1), both rows pass at #8333's merge `ed3388a7af` and are red at #9413's merge `69ded2eee4` and at #9015's (`01aaf811fc`), with main's four words exactly. Between `ed3388a7af` and `69ded2eee4` main holds only a STATUS render.

PR 9413 (ONEROUND, `oneround/no-carrier-edge`) mints a full revolve's copied vertices on their originals' stored points (`Construct::mev_copy`) and joins them through `fuse`. All three documents are full-turn revolves. The placement digest feeds the body's counts and then every stored point in arena order. Read on both trees, each moved copy has the same counts and the same set of points, bit for bit (hollow_tube_ring 14: 4 faces, 8 edges, 4 vertices, 4 points; axis_projection 53: 10, 18, 12, 12; revolves_on_one_axis 69: 6, 10, 6, 6). Only the points' order in the arena moved. So the three placements are re-cut at main's words with that reason. So are four rows of `intent_s2_c_world`'s `PRE_C`: hollow_tube_ring, axis_projection, revolves_on_one_axis and the viewer's `gallery_ring.pncad`. The test stops at its first bad row, so the last three were hidden behind the first; review found them. Read on both trees, each product has the same counts and the same point set, and its word moves from the old pin to main's at #9413's merge (hollow_tube_ring 1 solid, 4 faces, 8 edges, 4 vertices, 4 points; axis_projection 1, 10, 18, 12, 12; revolves_on_one_axis 1, 6, 10, 6, 6; gallery_ring 1, 4, 8, 4, 4). `PRE_C`'s note now admits a move of arena order alone, as the placement table's does. Nothing is filed on ONEROUND.
