---
id: the-touch-rounds-its-own-slack-and-admits-a-cell-past-chart-slack
kind: issue
title: The touch compares a line against a cell side less few_ulps rounded, so it admits a gap half an ulp past few_ulps; a turn out that is past chart_slack, and the cell keeps a one-ulp sliver of the extent's copy
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P3
cost: E
---


Found by `embedchart/extent-sliver` (unit
`a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`),
pinning the ulp boundary on the high side. A refusal, not an unsound
certificate: the cell keeps a sliver it should miss, so its pair is
presented on a copy it does not hold, and refuses or splits.

## Finding

`crates/topo/src/injective.rs`: the touch reads a line as touching a
cell where `line.lo() >= hi - few_ulps(hi)` / `line.hi() <= lo +
few_ulps(lo)` (in `present_chart_in`'s clip loop; `vacuous` spells it
`x <= hi + few_ulps(hi)`, `x >= lo - few_ulps(lo)`). Each right side is
a rounded `f64` add, so the touch admits a gap up to `few_ulps` plus
half an ulp. `sheets` reads a cell as missing a copy only where their
overlap is at most `chart_slack`, which is `few_ulps` of the largest of
the values and a turn: at `|u|` of a turn the two scales are one, and
the half ulp is past it.

Witness, pinned in
`injective::presentation_rows::a_cell_touching_a_line_from_above_misses_the_copy_of_an_extent_ending_on_it`:
the line `u ∈ [2π − 1e-13, 2π + 1e-13]`, the extent ending on its high
end, placed two turns down (`[−6.283185307179688, −6.283185307179486]`);
the cell from `−6.283185307179497` is touched by the rounded
comparison and overlaps the copy by `1.1546e-14` against a slack of
`1.1161e-14`, so `sheets` reads the copy met. The same row's other
lines and turns, and every case of the low-side row, are missed.

## What a fix needs

Read the touch's gap exactly (`hi - line.lo() <= few_ulps(hi)`: two
values this close subtract without rounding, Sterbenz), or give
`chart_slack` the half ulp the touch's rounding admits. Either is a
change to a stated concession's spelling, so say which. Then the pin
in that row goes.

## 2026-12-11: ONEROUND U13 (`oneround/chart-turns`)

`sheets` now moves a copy by the same enclosed turns a line is placed by,
so a cell whose side is the line's bound overlaps the copy by nothing,
below the line and above it; the overlap is still read with
`chart_slack` on a periodic axis (deleting it refused whole-turn cone and
cylinder rows: `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`).
`a_cell_touching_a_line_misses_the_copy_of_an_extent_ending_on_it`
replaces the two rows that pinned this. The touch still reads its
`few_ulps` rounded.

## Closed (2026-12-24, tracker clean-up): merged into `the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon`

`the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon` now carries this finding, its evidence and what its fix needs.
