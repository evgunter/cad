---
id: a-sweep-row-signs-a-chart-area-by-the-sense-bit-by-hand
kind: issue
title: sweep's a_loops_lift_runs_through_its_poles signs a chart area by the sense bit by hand; the rule's home is geom_brep::PolygonOrientation
status: closed
opened: 2026-11-14
priority: P4
cost: C
branch: embedsmooth/quick-embedbudget
closed: 2026-12-26
pr: 11453
---


## Finding

Found by TESSLANE's winding-rule unit (`tesslane/winding-rule`), 2026-11-14,
sweeping the test directories topo's fold census does not enter.

`crates/sweep/tests/a_loops_lift_runs_through_its_poles.rs` (the helper that
answers a lifted polygon's equal-area and whether it is polar) ends
`Some((if record.sense { area } else { -area }, polar))`: a chart polygon's
signed area turned into the face's area by the bit, by hand. The same spelling
in `mesh::trimmed`'s test `the_tilted_pairs_faces_keep_their_poles_as_sides`
reads `PolygonOrientation::of_polygon(&equal_area) == Some(PolygonOrientation::of_face(sense))`.

The row reads the stored lift (`topo::pcurves`' `Lift`), which is this program's
ground; `work.py territory` names S-TCOST and S-TINT for every test file, and
neither's charter is a rule's home.

## What closing it takes

Assert the polygon's orientation against `geom_brep::PolygonOrientation::of_face` and the
area's magnitude separately, as the mesh row does.

## Closed

The row asserts the polygon's orientation
(`PolygonOrientation::of_polygon`) against `PolygonOrientation::of_face`
of the face's sense, and the size of its area on its own, as the mesh row
does.
