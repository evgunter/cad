---
id: a-corner-bound-tied-against-a-spline-face-reads-on-with-no-bend-shown
kind: issue
title: A corner bound tied against a spline face reads On though no bend was shown
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## What

A corner's bound that ties at first order against a face descends to the
bends of the two (`crates/topo/src/bound_side.rs`, `Tie::descend`).
Against a spline face there is no certified bend, and the descent answers
`Descent::Unresolved(Unresolved::Uncertified)`: neither decided nor
riding. `boolean::sectors::measured_read`
(`crates/topo/src/boolean/sectors.rs:871`) reads that as `SideCode::On`,
the same code as a bound shown to ride the face. So a corner is told that
an edge lies on a spline face where nothing showed it.

The departure now covers most of it
(`geom_brep::curve_face::chart_departure`): an edge that
lies in the wall is shown to, by its image in the chart, and one that is
tangent to it and bends away reads the side it goes to
(`sectors::edge_on_carrier_rows::an_edge_tangent_to_an_unglued_curved_face_reads_where_it_goes`).

What is left is a tied edge that it proves neither of, which still reads
`On`:

- one that leaves the vertex over the chart's own side, in the wall's
  tangent plane there. A cylinder's seam below a tube that stands on its rim
  is one (`a_rim_arc_on_a_cylinder_beside_a_spline_wall.rs`);
- one at a crease or a pole of the chart, which has no certified arm;
- one so near the wall that the walk along it runs out of steps, or whose
  image is not certified;
- one that crosses a closed chart's seam on its way: the walk has no foot past
  the side it came to. One that starts on the seam is walked from either side;
- a divider, which has no edge behind it to walk where its face's section
  is not read.

An edge whose own face was glued one carrier with the spline face does not
reach this reading: `sectors::side_read` takes its `On` from the
glue's record.

The cases left are by inspection: none has a row of its own, and no pose is
known to finish with a wrong body. One that does makes this P0.

## Done when

A bound tied against a face with no certified bend reads a side, or `On`
from something that shows it, or refuses by name, in each of the cases left
above.
