---
id: a-flat-cut-across-a-curved-edge-warns-of-a-coincidence-it-made
kind: issue
title: A flat cut across a curved edge warns of an unproven coincidence that the cut itself made
status: closed
opened: 2026-12-23
priority: P1
cost: E
refs: [a-minted-pair-is-decided-per-op-with-no-cutter-field]
closed: 2026-12-24
pr: 10277
---

Reported by a person who asked why their part had two warnings. Any part
with a rounded outline and a flat cut across it gets them.

## What a person sees

Extrude a half disc (radius 5 mm, 4 mm thick) and subtract a box whose
side stands across the round edge. The checks list says, once for each
arc edge that the flat face crosses:

> the side wall over piece 0 of loop 0 step 0 of Extrude 2 shares one
> point with the end rim edge over loop 0 step 2 of Extrude 1 at the
> current values; not proven for others — Recourse: build them as one
> construction of the same variables

Nothing coincides. The face crosses the edge, as it does at every nearby
value, and the recourse cannot be followed. Measured on main at
`c05f211210a` with the drive example:

| shape | cautions on the subtract |
|---|---|
| round outline, box upright across it | 4 (two arc edges at each cap) |
| round outline, box tilted through the end cap | 2 |
| the same, with the tilt, the height, the thickness, or all three moved | 2 each |
| the same, box clear of the part | 0 |
| rectangle outline, box tilted through the end cap | 0 |

## Why

`sweep_direction` (`crates/topo/src/boolean/reduce.rs`) splits an edge
where it crosses a face (`split_at_crossing`), and records the new
vertex on that face with no margin, since a transverse pierce decides
nothing (`PendingRow::margin`).

- A line's two pieces go on to the next face (`j + 1`).
- A conic's two pieces go back to the **same** face (`j`), because a
  conic may meet a plane twice. There each piece's end is read against
  the plane by `read_on_plane`. The new vertex lies on the plane that
  cut it there, to rounding (a margin of 1e-19), so the reading is
  `Zero`, and `vertex_on_face` records it with that margin.
- `pend` finds the row already pending and fills in its empty margin. The
  row is now a coincidence decided from a value, and it is published.

A debugger shows it: on the round outline `push_vf` is reached both from
`split_at_crossing` and from `read_on_plane`, and on the rectangle from
`split_at_crossing` alone.

## What done looks like

- A vertex that a split minted on a face is not read against that face
  again. The crossing stays recorded as a pierce, with no margin.
- A real coincidence at such a vertex still warns: an arc whose own end
  lies on the plane, and a second face or edge through the same point.
- The class: every other place that sends the pieces of a split back to
  the face, edge or vertex that split it (a spline edge against a plane,
  the curved lanes, `read_lying_in`, `settle_deferred`).

`work/coincide/a-minted-pair-is-decided-per-op-with-no-cutter-field.md`
is a wider question (an op that recorded what cut each vertex would
decide nothing by value there). Ev put it off until the lint's false
alarms on one-face cuts proved noisy. This fix does not need its answer.

## Closed (2026-12-24)

PR 10277. The row of a vertex that a split mints strictly inside a face says what minted it (`MintedBy`): a crossing, which no margin decides there, then or later, or a touch, which is a coincidence. `pend` is the one place that a row takes a margin, so no reader of an edge's pieces has to know which end a crossing made.
