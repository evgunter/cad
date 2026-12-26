---
id: a-fold-the-tiles-do-not-resolve-reads-a-side
kind: issue
title: A fold the tiles do not resolve, beside a collapsed side, reads a side
status: closed
opened: 2026-12-21
priority: P2
cost: H
refs: [a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it, 9698]
rides_with: the-fold-evidence-is-a-point-sampled-normal-pair
closed: 2026-12-24
---

Filed by BOXFINISH's `boxfinish/collapsed-side-lever` (PR 9698), second
fix pass, item 4. Not an honest face in any corpus measured: a chart
that folds is a sheet doubled back on itself. `main` exempted every
such chart; the tiled reading exempts the ones it sees.

## What

`topo::spline_trim::chart_winding` reads `Fold` where two tiles that
share an edge read `S_u × S_v` against itself at their middles and one
of them reads no positive element (`Tiling::folds`). A fold close to a
collapsed side lies inside the row of tiles on that side, and those
tiles read no element whatever their depth, as the collapsed side's do.
The ladder quarters them (`chart_winding`'s costly order), but under
`TILE_READS` (64 quarter reads) a row of tiles along a side goes about
four quarterings deep. A fold nearer the side than a sixteenth of the
cell is never split from it, no pair reads it, and the region reads a
side across it.

Measured at the fix pass's head, over the whole chart as the region, at
the witness band:

- `x = (u − c)², y = u·v`, whose `u = 0` side is one point and which
  folds at `u = c`. It reads `Fold` for `c` = 0.1, 0.2, 0.3 and 0.6, and
  `Positive` for `c` = 0.02 and 0.05 (`area_rows`'
  `a_fold_in_a_tile_on_a_collapsed_side_reads_no_side` holds `c = 0.3`).
- The fan of `spline_trim_review_rows.rs`' `fold_beside_the_apex`: a
  radius with Bézier coefficients `0, −0.03, 1` folds at `v ≈ 0.029` and
  collapses again at `v ≈ 0.057`. It reads `Positive`
  (`a_fold_inside_the_tiles_on_a_collapsed_side_reads_no_side`,
  `#[ignore]`d on this row).

## What would close it

A signed reading of the element over a tile, not its magnitude alone:
the sign of `(S_u × S_v)·d` over the tile for a direction `d`, from the
Bernstein form of the cross product's net. A tile on a collapsed side
whose signed element is not single-signed holds a fold. The other
cheap means is to spend the budget splitting a side's row across the
side only, not into quarters, so the row goes deeper for the same reads.

## Closed (2026-12-24)

The tiles are gone, and a fold is no longer a question of a face's side. The
side is the sign of the loops' winding in the chart round a point clear of
the edges (`topo::spline_trim::side`), and the chart is right-handed about
its own normal on both sides of a fold, so what a folded chart reads is the
way its loop runs. `side_rows`' `a_loop_across_a_fold_reads_the_way_it_runs_in_the_chart`
holds it on this row's charts. A face that folds over itself is refused by
the embedding verdict (`a_folded_face_reads_its_loop_and_is_refused_as_meeting_itself`,
a bulging one and a flat one); tier 3 does not ask that question yet
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
