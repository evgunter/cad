---
id: readers-that-ask-a-spline-charts-metric-over-a-box-it-bounds-nothing-on
kind: issue
title: Three readers ask a spline chart's metric over a box that may have no width or stand a rounding past the domain
status: open
opened: 2026-12-29
priority: P2
---

## Finding

A spline chart's jet over a box (`injective::rect_jet`, off
`geom::NurbsSurface::rect_jet`) bounds nothing where the box has no extent on an
axis, or stands past the knot domain. So each caller has to guard its box, and
nothing in the types says so. Three pads do it, each its own:

- `injective::hair`, a few ulps into a range the caller names: `Presented::jet_on`,
  `corner_depth`, and `stands_clear` through `in_its_chart`;
- `cell_region::open_range`, the next float inside the domain.

Three readers in `crates/topo/src/injective.rs` and its modules do neither. Each
then reads less than it could; none reads more. Read off the code, with no body
found that meets one:

- **`over_segment`**, a separator's value along a straight path in the chart,
  read by its box and by its rate along the path. On a path that runs along one
  coordinate the box is flat, so the rate is lost and the box's reading stands
  alone. That is what the rate is there to help: a path at a shallow slope to
  the carrier stays undecided over far shorter pieces, so two faces that cross
  may be refused where the crossing could be shown.
- **`Stretch::holds_the_edge`**, whether an edge certainly runs beside a cell for
  longer than two joints. Its box runs from the cell to the far bound of the
  line's own enclosure, so it is not flat, but where the line is the domain's
  end, known to a bracket, the box stands a rounding past it. The edge is then
  not known to be there, and an empty cell is not read as empty.
- **`ends_apart`**, how far a corner's next edge starts from the shared edge's
  end. Its box is flat where the two ends differ on one axis alone. A gap that is
  not bounded keeps no fact for the corner. It is asked today only for a section
  of two analytic surfaces, whose jets need no extent, so nothing is lost until
  a spline face's edge keeps the fact.

**Two limits of the guarded ones**, both of which only refuse:

- a domain a few ulps wide has no room for the pad, and is refused everywhere;
- `in_its_chart` reads an end up to one `few_ulps` past the domain. A rational
  row's enclosure can pass its value by 1.16 of that, as PR 12123's review
  measured, so a curve on the domain's end may still be refused.

## Done when

Each asks a box the net bounds something on, by the one helper, or a line beside
it says why it need not; and the first two have a row on a spline chart.
