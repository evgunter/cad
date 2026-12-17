---
id: a-poses-extent-overhangs-its-lines-by-its-pieces-rectangles
kind: issue
title: A sphere pose's extent (injective::posed_extent) is the hull of its rows' pieces' placed rectangles, so it reaches past the face's lines by a piece's width at a corner, as the stored extent did by an end's rounding
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Found by `embedchart/extent-sliver` (unit
`a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`),
checking whether a pose's extent overhangs the way the stored one did.
Unmeasured: no witness is known to refuse on it.

## Finding

`crates/topo/src/injective.rs`, `posed_extent`: a sphere face read in
a pose takes as its extent the hull of the placed rectangles of its
outer loop's rows cut into `PIECES` pieces each (`pieces_of`,
`posed_cell`), each shifted by whole turns with `few_ulps` added at both
ends (`shift`). At a corner where a row runs into the face's line, the
hull reaches past the line by up to the width of the piece's rectangle
there, which is the piece's box in the pose, not a rounding. So a cell
just past that line can keep a sliver of the posed extent wider than
`chart_slack` — the stored extent's defect, which
`clearance::extent_of` now closes by meeting the corner's two rows,
but here wider and with no line read to meet it with.

## What a fix needs

Measure first: whether any posed witness refuses `Local` at a cell past
a line with a sliver of the posed extent. If so, the same meet at a
corner (a piece whose row holds the posed coordinate's line against the
next row's first piece), or the corner's vertex placed alone
(`posed_cell` of the vertex point) as each row's end.

## 2026-12-11: ONEROUND U13 (`oneround/chart-turns`)

`posed_extent` moves each piece by the enclosure of its whole turns (no
`few_ulps` added), and reads consecutive pieces as meeting within a row
only: at a joint two rows read one vertex by key through their own
carriers, and their meeting is the body's (the joint concession). The
overhang by a piece's rectangle this row describes is unchanged.
