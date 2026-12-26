---
id: a-zero-width-window-on-a-crease-reads-its-derivative-from-one-side
kind: issue
title: A zero-width window on a crease reads its closed derivative box from one side only
status: closed
opened: 2026-12-15
priority: P2
cost: E
closed: 2026-12-26
pr: 11476
---


Found by the delta re-review of PR 9313 (stage 3 of
`the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`).

## What happens

A window that has no width on one axis and lies on a crease there (a
piece of a crease line) reads `S_d` from one side of the crease only.
`NurbsBoxes::deriv_box_closed` (`ssi/enclose.rs`) drops the cells below
the crease, though its doc says "An axis of zero width keeps every cell it
touches". The jet (`NurbsBoxes::jet`, under `span_range`'s rule) also
reads a knot that is the window's lower end from the span it starts.
Along a crease `∇φ` takes a value from each side, so a reading meant to
hold both misses the lower one.

Measured by the reviewer's fuzz (`rerev9313/fuzz_rerev.rs`), over 98 268
lower- and upper-side samples on such windows:
- `deriv_box_closed`'s first-order partial on main: 9542 outside;
- the same met with the second-order reading (`ChartPhi::partial_closed`,
  before PR 9313's fix pass made `ChartPhi::about_middle` refuse these
  windows): 18 427 outside.

Every miss printed was on the lower side.

## Reachability

No caller on main reads such a window: the sweep's cells have width, and
the side pass and one-arc walk read zero-width windows on the wall's own
sides, which are not creases. PR 9313 has `ChartPhi::about_middle` return
`None` for these windows (`NurbsBoxes::on_a_crease`), so the second order
does not add to the miss. What would reach it is the carry unit's
planned move of the crease pass's `sweep::critical::along_line`, a
crease-line reader, onto `ChartPhi`
(`a-spline-implicit-arc-is-carried-to-its-node`).

## What closes it

`deriv_box_closed` keeps every cell an axis of zero width touches, as its
doc says, with a row of crease-line windows on both sides.

## Closed (PR 11476, 2026-12-26)

`deriv_box_closed` folds the span on each side of the knot
(`NurbsBoxes::cells_touched`), with the row
`a_window_on_a_crease_reads_its_derivative_from_each_side`. The jet keeps
its reading from the span a knot starts, which
`a_knot_is_read_from_the_span_it_starts` states on purpose.
