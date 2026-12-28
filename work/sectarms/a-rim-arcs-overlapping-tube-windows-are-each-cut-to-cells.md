---
id: a-rim-arcs-overlapping-tube-windows-are-each-cut-to-cells
kind: issue
title: A rim arc's overlapping tube windows are each cut to cells, so a many-span arc's first reading images each stretch of wall several times
status: open
opened: 2026-11-23
priority: P3
cost: M
---


Filed by the `sectarms/rim-pad-cells` lane (the fork's defect list,
fork-log row 280).

## What

A fitted spline × implicit arc's cells
(`pair_section::spline_implicit::cells`, `Enclosure::first`) are read
window by window: each window of the chart tube is cut to the knot
rectangle and halved to cells a rung wide, the cells the partner's form
clears dropped. Consecutive windows are a span's hull padded by the
rung, so on an arc of many short spans they overlap, and the same
stretch of wall is imaged once per window that covers it. Each image is
one `NurbsBoxes::rect_box`, which is where the first reading's time
goes (measured below).

## Measured

Test profile (unoptimized), the carry rows' wall at `s = 1`, one arc,
first reading only:

| partner | spans' control points | cells kept | `rect_box` calls | first reading | the listing |
|---|---|---|---|---|---|
| ball about `(0, 1.1, −3)`, radius `3.5` | 173 | 858 | 2084 | 0.35 s | 1.8 s |
| ball about `(0, 1.1, −1)`, radius `1.6` | 332 | 1628 | 3953 | 0.78 s | 3.1 s |
| ball about `(0, 1.1, −0.5)`, radius `1.2` | 453 | 2162 | 5242 | 0.93 s | 4.6 s |

Two arcs each, the same wall and profile (measured on a quieter box
than the table above, so compare within these two lines):

| partner | cells kept an arc | first reading | the listing |
|---|---|---|---|
| rod of radius `0.09` along the wall | 64, 64 | 0.06 s | 0.38 s |
| the same rod turned 30° in the wall | 1674, 1475 | 1.83 s | 4.68 s |

The turned rod's arcs are fitted in many short spans, whose windows
overlap, and are read in twenty-five times the cells of the straight
rod's for arcs about as long.

About five cells are kept per span, where an arc a rung wide needs
about two per rung of its length. Before the cells were read to the
rung and cleared (two-rung cells, read against their own span), the
same three first readings took 0.12, 0.23 and 0.29 s.

## Remedy

Sweep the union of the windows once: drop a cell that lies wholly
inside a window already swept, whose kept cells cover every point of it
the partner's form does not clear. Two readers want a window's own
cells and need care: the witness's reach (`Enclosure::carried`, the
cells of a window whose span holds the witness's parameter) and the
runs a site's foot is read over (`CarriedComponent::runs`, a window's
cells hulled with its span).

Separately, `rect_box` reads its derivative boxes off the whole span
cell on every call
(`work/ssiedge/the-chart-sweeps-first-order-box-reads-its-derivative-off-the-whole-span-cell.md`),
so every sub-rectangle of one span cell recomputes the same two boxes.

## Done when

A many-span arc's first reading images each stretch of its tube once,
and the three rows above cost no more than they did at two-rung cells.

## The image is dearer where it narrows (2026-12-14)

Site 1 of `sectarms/enclosures-read-a-weaker-bound-where-a-stronger-one-exists`
(branch `sectarms/enclosure-rect-box`) images a cell on the first-order
box first, and where that image does not clear, meets it with the hull
of the wall's net restricted to the cell. The restricted net is what
narrows the box below the span cell, so the second note under
"Remedy" no longer holds the image wide, but each cell that needs it
pays for a blossom restriction too: 1.2–2.2× a first-order box per
call in debug, 80% of it in `Interval::between` inside
`SpanRow::restrict` (callgrind). On a controlled A/B (one row at a
time, debug, the same box):
`carry_rows::each_point_of_two_close_rim_arcs_reads_on_its_own_arc_alone` 10.4–11.2 s on main,
15.5–16.5 s on the branch; `cells::rows::the_work_bound_grows_with_the_sections_first_reading`
4.0–4.7 s and 7.2–8.9 s. Imaging each stretch of tube once is worth
that much more now.

## Windows over runs of spans (2026-12-21, PR 9744)

`chart_tube` now hulls consecutive spans into one window while the run's
hull stays within its pad, so on an arc of many spans short against the
rung the windows no longer overlap span by span: one window covers what
several did. Spans wider than their pad are windows alone, as before, so
an arc whose spans are coarse still overlaps as described above. Not
re-measured on the rows in the table.

