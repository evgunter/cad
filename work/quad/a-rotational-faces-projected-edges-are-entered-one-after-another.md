---
id: a-rotational-faces-projected-edges-are-entered-one-after-another
kind: issue
title: A rotational face's projected edges are entered one after another, so a sphere face cut by four chords is the volume's critical path
status: open
opened: 2026-11-29
priority: P3
cost: M
---


Found by `quad/ball-cylinder-round-zero` (2026-11-29), measuring the
unit ball ∪ rod of
`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs`
(opt-level 2, debug assertions off, `CARGO_INCREMENTAL=0`, 4 cores), on PR 7873's branch.

## Measured

After that lane (each fitted chord's entry reads its length and schedule
at the jets' leading coefficients, and round 0's terms in the turn's
pass), a projected chord edge of 498 cubic spans costs about 0.055 s to
enter and read at round 0. Of that, the length bound is 0.023 s
(`projected_metric_length`, four pieces a span at two coefficients), the
schedule 0.004 s and the turn's pass, with round 0's terms, 0.029 s. The
ball's sphere face is cut by four such chords. `rotational.rs`
`face_entries` enters them one after another, so the face costs
about 0.2 s while the other faces finish in about 0.05 s each.
`decide_faces` maps faces, not edges, so this face sets the critical
path of the gate's round 0, which takes 0.30–0.38 s of wall time.

## What closing it takes

Either the edges' entries mapped in parallel, or one entry made cheaper:

- **Parallel**: through `geom_core::k_stats::map_detached`, the one
  sanctioned map. It requires `sym::decisions_are_thread_portable`
  and the face walk's serial mode (`FaceWalk::Serial`) to be honoured
  inside the lane, which couples the lane to the walks. Those walks are
  reworked by `quad/widest-first` ([tolerance.measure]).
- **Cheaper**: the length bound read at the schedule's pieces in the
  turn's pass instead of at four pieces a span. That halves an entry
  but widens the bound, and with it every round's map-residual pad
  (`RotationalChartQ::residual`), the floor the measurement door reads
  to. It needs that widening measured and stated.
