---
id: a-spline-half-a-turn-long-refuses-its-volume-as-reaching-the-axis
kind: issue
title: A cylinder wall trimmed by part of a one-span spline refuses its volume, saying that the spline reaches the axis
status: open
opened: 2026-12-27
priority: P3
cost: M
refs: [a-split-spline-edges-image-stands-a-turn-from-its-pieces]
---

Found by LATHE on main `2679730657`.

## Finding

A pin of radius 0.5 and height 1.2, whose seam goes once round it as one exact
rational span of degree 6 (`round` in
`crates/sweep/tests/a_spline_seam_on_a_round_wall_is_cut.rs`, `pin(2.0, true)`).
Met with a block that keeps it below 0.6 m, the seam is cut at half its length,
and the result is refused:
`VolumeUncomputable { QuadratureUnsupported { "a projected edge whose chart speed
or turn reads no enclosure — its carrier reaches the chart's axis" } }`
(`edge_entry`, `crates/geom-brep/src/props/quad/rotational.rs`). Kept below
0.7 m, it answers. Every ε tried refuses (1e-6, 1e-9, 1.37e-12).

The words are false: the seam stays 0.5 m from the axis. Presumably a piece's
hull holds the axis though the curve does not. Not traced.
