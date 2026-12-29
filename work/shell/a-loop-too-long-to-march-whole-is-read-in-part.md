---
id: a-loop-too-long-to-march-whole-is-read-in-part
kind: issue
title: A loop of two walls within about a degree of each other is too long to march whole, and an edge that needs more of it refuses
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Two walls whose rulings share no direction are read over a ball that holds their
whole section (`topo` `replace_face::read_across`,
`geom_brep::pair_section::whole_section_ball`). Where the walls cross within
about a degree of each other, the loop is about a hundred times as long as they
are wide, and the march refuses to follow it whole, most often as
`SelfCrossingLocus`: at the loop's sharp tips it reads its two sides as one
crossing itself. The section is then read near the edge. An edge that needs more
of the loop refuses as `MovedEdgeCause::CutOpen`.

Lengths are in mm. A body whose shell exists and that refuses so: a run of radius
10 less a through hole of radius 0.9 at 1°, its axis 5.1 off the run's; the hole's
two seams from 5.13 rad and the run's two from 0.02; walls inset by 0.3. The hole
is 1.2 m long. The same hole at 1.5° shells, and so does one of radius 2.5 at 1°,
4.4 off.

Below a degree the union or the cut that would make such a body mostly refuses
first, for reasons of its own, and two rods fused side by side at 0.001° to 6°
keep the answers that they had when every section was read near its edge. So no
body that someone draws is known to need this, which is why the row is not P1.

The time is in this row too: two such rods at 1° to 5° shell in 1.5 to 3 s where
they took 0.4 to 1.2, since the whole loop is marched for edges that use little of
it.

## Done when

The body above shells to its closed volume, or the refusal names the angle.
