---
id: a-chart-corner-is-read-by-vertex-key-in-corner-cut-and-by-the-lifts-chain-in-the-image-ends
kind: issue
title: A chart corner is read twice: by vertex key in corner_cut (and run_on's joints), by the lift's chain adjacency in the image ends
status: open
opened: 2026-12-05
priority: P3
cost: E
---

## Finding

Found by `embedchart/clip-end-k` (PR 8328) on merging main after
`embedchart/grid-on-line` (PR 8309); `briefs/fix-clip-end-k.md` asked
that grid-on-line's corner read be folded onto one helper if small.

Two readers name the lines that meet at a chart corner:

- `crates/topo/src/injective.rs`, `corner_cut` (and `run_on`, through
  `joints`): from the `Boundary`, per vertex key, the `Iso` of each
  half-edge ending there; a corner is two such lines on different axes.
- `crates/topo/src/clearance.rs`, `image_ends` (since PR 8328): through
  the loop's lift, `Lift::joint_point` / `exit_point`, the meet of a
  row's coordinate line with its neighbour's in chain order.

They read the same values (each line's held value is its `Iso::at`), so
they agree today, but they decide "these two lines meet here" by
different structure: a vertex key against chain adjacency on one sheet
of the lift. Designer A of the clip-end pair
(`origin/embedchart/design-clip-end-A`) proposed one helper on
`Boundary` (vertex to its two lines) read by `corner_cut`, `run_on` and
the image ends; K read the lift instead, which needs no key and knows
the sheet. Not folded in PR 8328: `corner_cut` reads only the lines, not
any end, so folding it is a refactor of grid-on-line's reader with no
behaviour to pin.

## What a fix needs

One reading of a chart corner for both: either the image ends' corner
carried onto `Boundary` per vertex (from the lift, so the sheet is the
lift's), read by `corner_cut` and `run_on`, or `corner_cut` reading the
lift's corners. A row where a vertex key and the chain disagree (a
vertex the loop passes twice, as at a seam) decides which.
