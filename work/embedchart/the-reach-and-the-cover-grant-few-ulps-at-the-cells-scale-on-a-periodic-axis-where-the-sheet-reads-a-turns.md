---
id: the-reach-and-the-cover-grant-few-ulps-at-the-cells-scale-on-a-periodic-axis-where-the-sheet-reads-a-turns
kind: issue
title: inward, meets and covered grant few_ulps at the cell's scale on a periodic axis, where sheets reads chart_slack at the scale of a turn
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P3
cost: M
---

## Finding

Found by `embedchart/clip-end-k` (designer B of the clip-end pair,
`origin/embedchart/design-clip-end-B`).

`crates/topo/src/injective.rs`: `inward` takes a span's ends
[`few_ulps`] in at the span's own values, and `covered` and `meets` read
a range's copies a turn away (`turned_copies`, `wrap`) against that. A
range on a periodic axis was rounded where it was stored, near `τ` where
`few_ulps` is `1.1e-14`, and is read at a cell near `0` with
`few_ulps(0) = 1.8e-15`. `sheets` reads its overlap slack as
`chart_slack`, `few_ulps` at the larger of a turn and the values
involved, so the sheet and the clips grant different slacks to one
rounding on one axis.

`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`'s
"Mechanism" section measured the effect (review B's `M9`) and why a
blanket turn-scale slack is not the sound form: per copy, the larger of
`few_ulps` at the stored end and at the cell. Its witness closed by
reading an end at a corner as the corner (`embedchart/clip-end-k`), so
no known witness refuses on this today; the inconsistency stands for an
end that is at no corner (a range ending at a vertex whose other edge
holds no coordinate line).

## What a fix needs

Per-copy slack carried by `turned_copies`, read by `meets` and
`covered`, with rows in both directions (a range stored near `τ` running
`few_ulps(τ)` into a cell near `0` reads as not reaching; one stored
near `0` read a turn up keeps the cell's), and the census door on the
witnesses.

## 2026-12-11: ONEROUND U13 (`oneround/chart-turns`)

`sheets` moves a copy by enclosed turns and still reads its overlap on a
periodic axis with `chart_slack`; `inward`, `covered` and `meets` keep
`few_ulps` at the cell's scale. Both were kept by U13 (deleting them
refused valid classes, `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`),
so the mismatch this row names stands.

## Closed (2026-12-24, tracker clean-up): merged into `the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon`

`the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon` now carries this finding, its evidence and what its fix needs.
