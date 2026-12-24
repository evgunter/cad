---
id: a-split-lines-gap-zero-reads-its-midpoint-half-a-band-looser-than-its-row
kind: issue
title: A split line's Gap = 0 is decided on its midpoint, so one end may sit 1.5 bands off the tool while the row says both ends are on
status: open
opened: 2026-12-06
priority: P2
cost: E
---


Found by PR 7481's delta review, 2026-12-06 (BY-INSPECTION, likely).

`crates/editor-core/src/eval/measure.rs`'s plane-pose × line-edge `gap`
reads the line's signed midpoint offset once `measure_line_parallel_to_plane`
decides the ends' offset difference Zero (within the band z). So `Gap = 0`
holds for |mid| ≤ z while the ends may differ by up to z: one end can sit
up to 1.5z off the tool. The split's line row it quiets says both ends are
ON (each within z). The assertion is looser than the row by half a band.

## What done looks like

`Gap = 0` on a line edge holds only where both ends read zero (e.g. decide
each end, or bound the midpoint by z/2 when the difference is decided), with
a pin of a line whose one end is 1.2z off the tool reading nonzero.

2026-12-24: still so. The reading is `line_off_plane` / `line_offset` in `eval/measure.rs` now, and its doc claims zero exactly where both ends are on, which the midpoint does not show.
