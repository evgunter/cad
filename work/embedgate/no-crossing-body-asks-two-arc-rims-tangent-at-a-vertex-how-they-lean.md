---
id: no-crossing-body-asks-two-arc-rims-tangent-at-a-vertex-how-they-lean
kind: issue
title: No body asks two rims in two arcs each, tangent at a vertex, how their walls lean
status: open
opened: 2026-12-24
---


## Finding

`sweep`'s `two_bosses_crossing_from_a_common_vertex_are_not_embedded` (`crates/sweep/tests/two_curved_rims_tangent_at_a_vertex_alone.rs`) is the body that goes red when the tied-vertex arm's one-sided case stops asking how the walls lean (`injective::opening`). Each of its rims is one segment. No body asks the same of rims in two arcs each.

Today the two agree: with the arcs' vertices off the touch, each wall is read there by the one conic of both arcs, as a whole rim is, and two such bosses leaning straight apart (0.05 along `x`) are `Embedded`. The row is for the day such arcs are read as a run (`Curved::run`), or a vertex of one stands at the touch.

## Tried (2026-12-24, at 1e-9)

`bosses_leaning_across`, with each rim in two arcs of half a turn:

- **Leaning along the rims' tangent as well**, by 0.1, 0.25 or 0.35, the vertices turned to seven places about the rim: no body. The two bosses that stand apart, which the fixture starts from, are refused by the union, `CurvedPierceUnsupported` with no trim, a ruling or rim of one against a wall of the other.
- **Leaning straight across** (0.05 along `x` alone): the body builds, once a wall's own ruling is restated with neither its image nor the sweep that declared it. It is no row for this: the two tops then overlap, and it reads `Crosses` there with or without the lean's question. Its four walls asked alone read `Refused` (`Sliver`) with the question and `Crosses` without, so neither reading is the false `Embedded` that the row is for.

The lean along the tangent is what holds the two tops apart, so the first is the body wanted. It waits on the union, or on a fixture that states the two bosses without one.
