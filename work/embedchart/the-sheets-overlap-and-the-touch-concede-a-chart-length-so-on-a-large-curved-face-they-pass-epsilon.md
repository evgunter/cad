---
id: the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon
kind: issue
title: The touch, the cover, the reach and the sheet's overlap each take their few ulps of the chart at another scale, so one rounding is granted more than one slack
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

`injective.rs` lets a few ulps of the chart go in five readers: `sheets`'
overlap, `on_canonical_sheet`, the touch, the cover and the reach. **What is
left here is the slacks' sizes in the chart**, in the merged sections below.

**Their size in metres is held** (PR 10210). A strip is dropped only to a
quarter of the band's escalation, by the chart's greatest speed over the cell
(`Strips`), so that the neighbouring cell, which holds the strip, is sure to
be asked. The argument and its limit are in the module docs ("A dropped strip
is the neighbouring cell's."), and `presentation_rows` pins each reader. One
gap in it is open: a cell that a curve reads does not hold the strip up to a
line beside the curve
(`work/embedgate/a-cell-past-a-line-and-its-neighbour-can-both-leave-unread-the-strip-the-touch-drops.md`).

A change to a slack's scale here changes which strips are dropped, so it is
held to the same cap.

The same slacks are read by
`work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`
(P1), which asks which reading of a corner's end they should share. If its
answer deletes a slack, that part of this row goes with it, so read it first.

## Merged from `few-ulps-is-taken-at-several-scales-across-injectives-readings` (2026-12-24)

Each reader takes `few_ulps` at another scale: `covered` at each end of
`want`, `vacuous` and the touch at the bare end, the zero-width guard at the
larger of the two ends, `chart_slack` at the larger of the values and a turn.
`continues` admits two arcs of one conic whose widths sum to no more than
`TURN + few_ulps(TURN)`, so arcs that overlap by less than that read as
meeting only at their ends.

**The guard cannot move without the touch** (measured on PR 7086): with the
guard alone on `chart_slack`,
`a_filleted_drum_certifies_across_its_fillet` at `Interval` refused at depth
40. A scale change moves what is dropped, so measure the injectivity rows and
the tour walk before and after. Move them together, or say at each site why
another scale is the one that rounds.

## Merged from `the-touch-rounds-its-own-slack-and-admits-a-cell-past-chart-slack` (2026-12-24)

The touch compares a line against the cell's side less `few_ulps`, a rounded
`f64` add (`present_chart_in`'s clip loop, and `vacuous`), so it admits a gap
up to half an ulp past the slack it states. Reading the gap exactly
(`hi - line.lo() <= few_ulps(hi)`, no rounding for two values that close)
mends it. The body-side effect is gone: `sheets` moves a copy by the same
enclosed turns that a line is placed by
(`a_cell_touching_a_line_misses_the_copy_of_an_extent_ending_on_it`).

## Merged from `the-reach-and-the-cover-grant-few-ulps-at-the-cells-scale-on-a-periodic-axis-where-the-sheet-reads-a-turns` (2026-12-24)

`inward`, `covered` and `meets` grant `few_ulps` at the cell's scale on a
periodic axis. A range stored near `τ`, where `few_ulps` is 1.1e-14, is read
at a cell near `0` with 1.8e-15, while `sheets` reads the turn's scale. No
known body refuses on it now; it stands for an end that is at no corner. A
blanket slack at the turn's scale is not sound
(`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`,
"Mechanism"). The form that is: per copy, the larger of `few_ulps` at the
stored end and at the cell, carried by `turned_copies`, with rows in both
directions.
