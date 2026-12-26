---
id: leaves-lines-scan-of-a-chart-curves-other-copies-is-pinned-by-no-row
kind: issue
title: leaves_line's scan of a chart curve's other copies by whole turns is pinned by no row: sheets refuses first
status: closed
opened: 2026-12-01
closed: 2026-12-24
priority: P3
cost: C
---



## Finding

From `embed/cone-image`'s re-read (2026-12-01).

`leaves_line` (`crates/topo/src/injective.rs`) reads the corner's other
edge on the copy of its chart curve through the vertex, and scans every
other copy by whole turns that could meet the rectangle `R` (`copies`,
`copy_misses`): one that meets it refuses `Local`. A mutant that skips
that scan for a focal arc (`copies_skip`) leaves every unit row and
every body leg green.

**Why no fixture reached it.** The curve lies in the face's extent, so
a copy a turn on that meets the cell puts two copies of the extent in
the cell, and `sheets` refuses that `Local` before any corner is read.
Tried on a cone's rim: a section arc most of a turn long, in a cell
that reaches round to the arc's stretch a turn on, never reaches
`present_line_corner`. On a ruling the held axis is the periodic one and
`R` is under a turn wide, so another copy of an arc no longer than a
turn does not meet it. What is left is `R`'s part OUTSIDE the cell, its
reach to the vertex and the line, a few ulps to the band wide; no
fixture was built there.

The scan is stated as defence at its site. The same holds for a
harmonic curve on a cylinder, which the scan was written for; whether a
row pins it there was not checked.

## What would close it

A fixture whose other copy meets `R` only in its reach past the cell,
red under the scan skipped; or the argument, at the site, that `sheets`
and the vertex's own check cover that reach, and the scan's removal.

## Evidence (EMBEDCHART node-corner fix pass, 2026-12-03)

`leaves_line` and `leaves_curve` now share one piece walk
(`walk_from_vertex`, PR 8052). A mutant that skips every copy but the
vertex's there turns
`injective::presentation_rows::a_rulings_corner_is_read_by_the_line_only_where_the_curve_leaves_into_the_face`
red ("the helix's turn before passes through the cell"): a helix
longer than a turn on a ruling's corner reaches the scan, and the
general scan is pinned there. The focal-arc case this row names, a
curve no longer than a turn, is still reached by no row.

## Evidence (EMBEDCORNER's `embedcorner/coordinate-line-corner`, PR 8159)

The premise that `sheets` refuses first does not hold for a straight
other edge nearly a turn long. Its copy a turn on can meet the line
corner's hull while the cell meets one copy of the face's extent only.
The reviews of PR 8159 showed this (probe 2b on
`embedcorner/review-coordinate-line-corner-a`, and
`rb_c2_long_o_whose_copy_meets_the_cell` on `-b`).

The scan is held there together with the wall test over the hull at the
copy's far end's wall. Each guard covers the other, so turning off only
one of them leaves every row green.

PR 8159's row
`presentation_rows::a_long_other_line_whose_copy_meets_the_cell_is_not_read`
is red when both are asked over `R` alone. So the scan is pinned in
combination, not alone.

## Closed (2026-12-24, tracker clean-up): fixed

The scan is pinned now. `walk_from_vertex` (`crates/topo/src/injective.rs`) is one walk for `leaves_line` and `leaves_curve`; skipping its other copies turns `a_rulings_corner_is_read_by_the_line_only_where_the_curve_leaves_into_the_face` red, and `a_long_other_line_whose_copy_meets_the_cell_is_not_read` holds the straight case together with the wall test. Both rows are on main. The focal arc no longer than a turn is reached by no row, and none was found for it.
