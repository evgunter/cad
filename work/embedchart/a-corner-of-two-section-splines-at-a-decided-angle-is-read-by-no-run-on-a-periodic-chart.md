---
id: a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart
kind: issue
title: A corner of two section curves, neither held on a chart axis, has no reading whose zero stops at the vertex, so two valid bodies refuse Departure
status: closed
opened: 2026-12-23
priority: P2
cost: M
refs: [two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator]
closed: 2026-12-24
pr: 10438
branch: embedgate/edge-on-its-surfaces
---

## Finding

From `embedgate/one-shared-run` (2026-12-23, f64, ε 1e-9, main
`5b766bc820`). `reading_in`'s one-shared curved arm
(`crates/topo/src/injective.rs`) reads a shared curve and its unshared next
as one run on a chart with a periodic axis only where the two meet at a
straight angle (`shared_run`). At a decided angle it keeps the curve's own
reading, and for a section spline that reads nothing: its row has no form
past the vertex (`Through::stops`), so it is never read alone past a curved
next edge. The corner is read in no cell.

**Bodies that reach it**, with the straight angle read:

| body | face, vertex | lean (m) |
|---|---|---|
| `sweep::all tang_circle_cylinder::a_tilted_rod_through_a_rim_builds_at_its_sliced_volume`, ∪ | cylinder 4v3 at 9v1 | 0.418 |
| the same, `∖` | cylinder 1v3 at 16v1 | 0.073 |
| `sweep::all conic_edge_curved_face::a_rim_crossing_builds_in_every_op` | sphere 3v5 at 10v1 | not logged |

These are vertices where three surfaces meet, each pair along its own
section edge, so each of the two faces sharing one edge leaves the vertex
along another of its own.

## Why it was left

The run's region argument (`past_read`, "a curve run on along the next
edge") reads no angle, so it covers this corner. What stops the bodies is
the separator. With the lean dropped in a scratch build both faces are
presented, each by a run on past the one shared edge along a different
edge, and the pair splits to the depth floor:
`two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator`.
Nothing measured was freed.

That row's fix reads such a corner a second time over the axis the next edge
is held on. Neither edge here is a coordinate line, so it does not reach this
one; what is left is `a-corner-whose-other-edge-is-on-neither-chart-axis-has-no-second-reading`,
merged below.

## What a fix needs

A second reading of this corner, or a separator, first. Then the lean gate can go: argue the reflex corner (the
run's zero turns there and the face is over a straight angle) and measure
the cost of a corner that is `Local` at every depth where it is `Structural`
today.

## Merged from `a-corner-whose-other-edge-is-on-neither-chart-axis-has-no-second-reading` (2026-12-24)

The second reading that is missing. Where a face turns off a shared section at
an obtuse corner, the curve reading takes the two edges as one run, so its
zero is past the vertex along the next edge. A partner that runs straight on
has its zero past the vertex too, and no separator holds both.
`across_the_line` (`crates/topo/src/injective.rs`) gives a second reading over
the axis that the next edge is held on, where the zero stops at the vertex. It
needs a coordinate line, and a second section or a spiric is none.

With the corner above read as well (a scratch build), the pairs that stop
there are the tilted rod through a rim (∪, cylinders `8v3` and `11v1` at 10v1)
and the rim crossing (sphere `3v5` and cylinder `4v1` at 10v1).

One way: a chart sheared so that the next edge has no width. Whether the
graph's signs survive the shear is not looked at.

## Closed

The corner is still read by no run, and needs none. Where it is under a straight
angle it is read in columns along its next edge, no curve read past its end
(`along_the_next_edge`), so its zero stops at the vertex. The frame is affine,
so the graph's signs are read in it as in the chart. Where it is reflex it stays unread, and the pair is
parted by the unread face's surface: the other face's side is a shared row, zero
there by tier 3's fact that this face's image of the edge lies on that surface
(`Tier3Facts::on_surface`, `edges_on_its_surface`).

Both bodies are embedded, in every op
(`sweep::all a_corner_of_two_section_splines_is_embedded`, one op of each).
Without either reading every op of both refuses, `Departure`. The tilted rod
needs the second, but for its intersection, which either frees; the balls across
the rim need the first, and half their ops both.
