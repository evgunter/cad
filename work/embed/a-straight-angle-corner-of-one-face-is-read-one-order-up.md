---
id: a-straight-angle-corner-of-one-face-is-read-one-order-up
kind: unit
title: a corner of one face whose edges meet at a straight angle is read one order up: the bend's sign over the piece at the vertex, and the dip within ε
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: embed/corner-order-up
refs: [8624]
---



## Where it comes from

The finding and its measurement:
`a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided`.
Three designers weighed it and agree after three rounds and a
measurement (the record is on
`analysis/design-fork/a-straight-angle-corner-of-one-face-read-at-first-order`).
The words it adds to `docs/DESIGN.md` `[topology.tiers]` are with Ev
on their own PR; this unit builds under the sentence Ev ratified on
PR 8533 ("each reading it stands on is a sign, read off its
enclosure and held against no band, or a distance, decided within
ε") and merges only once Ev has answered.

## What the unit makes true

A face's two edges meet at a **straight angle** where they leave a
vertex along opposite rays. The second edge is then tangent to the
first edge's curve continued past the vertex, and its first-order
rate off that curve is zero at the vertex, so no piece holding the
vertex is ever signed at first order.

- The rate at the vertex's own parameter is read first. Where it is
  one sign, the corner is read at first order as today.
- Where it contains zero, the piece at the vertex is read one order
  up: the **bend** (the second derivative of the edge's height off the
  continued curve) by its sign over the piece, off its enclosure; and
  the **dip** (how far the edge could stand on the wrong side beside
  the vertex), at most (rate at the vertex)² ÷ (2 × least bend over
  the piece), in metres through the chart's speed, decided within ε
  on its own beside the gap the vertex already concedes.
- Bend to the face's side: the corner is read from its shared edge
  (the line reading), as a convex corner is.
- Bend away, or undecided: the corner falls to the one-run reading
  where that reading exists, exactly as an unread line corner does
  today. Else it is unread.
- An enclosure of a chart curve's second derivative exists for the
  row kinds with a closed form (`Harmonic`, `IsoLine`, `IsoArc`). A
  kind with none reads the whole line: its bend is undecided and it
  behaves as today.

## Not this unit

- The one-run reading on a cylinder's, a cone's or a sphere's chart:
  `work/embedchart/a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`.
- The widths read as signs:
  `the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate`
  (this unit stacks on it).
- The 52ε gap that still refuses the witness body:
  `two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`.
- A curve tangent to an axis's columns at a vertex:
  `a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell`.
