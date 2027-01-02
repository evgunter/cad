---
id: chart-island-winding-is-a-second-reader-of-a-spline-walls-island-side
kind: issue
title: A wall face's ring island closed by a planar chord is sided on the chart (chart_island_winding), a second reader beside the island paths, and refuses a run holding a spline edge
status: open
opened: 2026-11-20
priority: P2
cost: M
---

Found by PR 7187's sweep (`sect/rimside-retires`), 2026-11-20.

## What

Two readers in `crates/topo/src/chord_join.rs` answer "which side of a ring
island in a face holds the face's outer loop" for a spline wall:

- `chart_island_winding`, on the wall's chart, closed along the plane the
  solid's chords lie in. `boolean/join.rs` `ring_run_turn` reads it for
  `IslandClosing::Wall`.
- `path_island_winding` / `path_island_winding_closed_by` (and, since PR
  7187, `loop_holds_outer`), chart-free. They read a spline wall as
  `Carrier::Wall` wherever `SplineWall::of` offers paths; `ring_run_turn`
  reads them for `IslandClosing::Carried` on a spline face.

Which reader a spline wall's island gets depends on how its chord was
minted, not on the face. PR 7187 retired `RimSide` into the path reader
for one-site loops. This is the remaining pair. Not measured: whether a
pose exists where the two disagree, and whether the chart reader covers
walls the path reader cannot offer a path on (`SplineWall::of` returns
`None`), which would be the reason to keep it.

## Merged from `a-wall-islands-planar-closing-reads-its-run-on-the-chart` (2026-12-24)

The chart reader also refuses what the path reader reads. `boolean::join::ring_run_turn` winds a wall face's island closed by a planar chord (`IslandClosing::Wall`) with `chart_island_winding`, which walks the run through a closed-form azimuth box per edge. A spline edge has none, so a run holding one refuses `EdgeCarrierUnsupported { site: RingRun }`. This holds for a cylinder wall as well as a spline wall. A wall that a carried chord divided earlier in the join (a ball piercing it), and that a planar chord then closes an island on (a box piercing it too, in the same operation), would reach it. No body is known to.

Done when a wall face's island closed by a plane section winds by the path, as `IslandClosing::Carried` does (`path_island_winding_closed_by` with the plane section as the closing curve), the spline guard narrows to the closings that cannot read one, and a row closes a wall island by a planar chord across a run holding a spline chord. The guard's `Quadric` half is `work/orbit/a-ring-on-a-torus-face-bounded-by-a-marched-edge-has-no-ring-run-winding.md`.

## What the chart reader is now (2026-12-24)

`chart_island_winding` is replaced by `chord_join::chart_island_region`,
which hands the island to the one planar reader of a loop's turn on the
wall unrolled (`crates/topo/src/loop_winding/wall.rs`), with that
reader's refusal. It is still asked beside the island paths, and a run
that holds a spline edge still refuses before it, so this row stands.
