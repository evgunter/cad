---
id: the-vacuous-touch-keeps-few-ulps-past-a-cells-side
kind: issue
title: vacuous reads a cell as empty beside a line it may not be wholly past, up to a joint's width and a few roundings
status: closed
opened: 2026-12-19
closed: 2026-12-27
---


## Finding

`vacuous` (`crates/topo/src/injective.rs`) read a cell as holding none of the
face beside a line that touched it by one value, within `few_ulps` of the
cell's side. The line could be of any width, and a face that came back between
the two went unread.

## How it closed

A cell past a line is empty where an edge of the line certainly runs beside
some of the cell and
no line facing it may stand between the two (`injective::joint::Behind`), one
outside the cell's own list included (`beyond`). That is true at every value,
whatever the line's width and distance, so no touch is asked and no allowance is
made. A slot narrower than a joint over a cell full of the face, which the
touch read as empty, is refused
(`a_cell_off_a_line_is_empty_only_with_nothing_facing_it_between`).

The bodies that needed an allowance hold without one. By the width: the bar on
the meridian plane, the coaxial seam on the grid and off it, the vertex on the
box face and the notched half donut at `Interval`, the node of one shared arc
and the wedge through a collar. By the few ulps: the notched half donut at
`f64`, mirrored, at ε `1.37e-12`.
