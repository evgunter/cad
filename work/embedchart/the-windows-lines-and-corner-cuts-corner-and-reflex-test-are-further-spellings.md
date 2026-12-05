---
id: the-windows-lines-and-corner-cuts-corner-and-reflex-test-are-further-spellings
kind: issue
title: The whole-turn window's stored lines and corner_cut's chart corner and reflex test are further spellings of a coordinate line and a corner: fold them onto one corner helper
status: open
opened: 2026-12-05
priority: P3
cost: M
---


## Finding

From the reviews of `embedchart/grid-on-line` (PR 8309, 2026-12-05,
both reviewers). That unit added three readings that restate facts the
boundary already has a spelling for:

- **A coordinate line, a third time.** `cover::PeriodicChartWindow::step`
  records a step as a line held on a channel where its span box's two
  ends on that channel have one structure bracket (lo == hi), beside
  `clearance::iso_of` (variant and zero-coefficient reading, the one
  `Boundary` is built from) and `Lift`'s corner reading.
- **A chart corner, a third time.** `injective::corner_cut` reads a
  corner as a vertex with exactly two half-edges, coordinate lines on
  different axes, seams not counted, beside `corners` (the vertices two
  clips' edges share) and the convex corners `sides_are_the_faces`
  reads.
- **A reflex test, a second time.** `corner_cut`'s reflex test (an edge
  runs from the vertex away from the face's side of the other's line,
  by `forward` and `face_side`) beside `sides_are_the_faces`' `convex`.

Nothing is wrong today: each reading is sound on its own (the window's
lines only choose where a whole turn starts; any start holds the face).
But a fourth caller will pick one, and they can disagree on a harmonic
row whose box is wider than its value, or a corner a joint makes.

**Fold:** onto the corner helper on `Boundary` that
`embedchart/clip-end-k`'s designer proposes, with `iso_of` the one line
reading. The window's lines would come from the lift's rows read by
`iso_of` (it reads `Pcurve` and a `Lift`, which `cover` does not hold
today, so this is not a one-line change).

## Two more spellings (`embedchart/opposite-quadrant`, PR 8336)

`corner_cut`'s chart corner is now one function, `chart_corners`, which
`rect_corners` reads too. Two spellings remain of "a vertex's two lines
are the rectangle's sides": `zero_of`'s corner of two clips (both
clips hold the vertex) and `rect_corners` (its lines touch the sides,
no clip holds it). `zero_of` reads the second only where the first
names nothing, so they cannot disagree on a zero, but a fold onto the
corner helper would read one.
