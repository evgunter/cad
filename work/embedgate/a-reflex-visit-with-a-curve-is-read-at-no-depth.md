---
id: a-reflex-visit-with-a-curve-is-read-at-no-depth
kind: issue
title: A vertex a face passes twice, one pass with an arc and past a straight angle, is read at no depth
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## Finding

`read_visits` (`crates/topo/src/injective.rs`) reads a vertex shared alone one corner a visit. A visit of two lines is read at any angle. A visit with a curve is read by a quadrant, which holds a sector under a straight angle alone (`visit_reads`). So a face with a visit of a line and an arc, or of two arcs, at 180° to the band or past it, is refused.

- Beside a visit of two arcs the pair is refused at once: `Uncertified`, `Departure`.
- Beside a visit with a line the walls together are typed `Local` (`beside_read`: a line there may be read beside a corner of two others), so the pair is split until its budget or its depth runs out.

Rows: `visit_rows::a_visit_that_is_no_convex_corner_refuses_the_face` holds both answers. No body is known that needs it.

## Next

A lone corner past a straight angle is read in two pieces on a plane (`present_cut_corner`), and one running straight on through the vertex as a side (`present_plane_corner`). Either would serve a visit, with the other visits' walls admitted as `read_visits` admits them, and its cover argued there.
