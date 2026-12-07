---
id: a-moved-edges-region-reads-the-dihedral-at-one-point
kind: issue
title: The moved edge's region reads the dihedral's sine at the old edge's middle, not its least over the edge
status: open
opened: 2026-12-07
priority: P2
refs: [the-offset-lane-asks-the-section-value-over-the-old-edges-ball]
---


Filed by SHELL's moved-region unit (`the-offset-lane-asks-the-section-value-over-the-old-edges-ball`).

`topo` `replace_face::moved_region` inflates the old edge's ball by twice the first-order slide `(|r_a| + |r_b|) / sin θ`, with `sin θ` and the bend guard (`offset_moved_edge_bend`, `½·sin θ − κ·s`) read **at the old edge's middle**. Where the dihedral's sine dips along the edge below its value there, the slide at that point is larger and the ball can be short of the moved edge.

**This costs hit rate, not soundness.** `replace_face::inside_its_reading` holds every derived section's edge, once its ends are read, inside the ball its poses were read across (`offset_moved_edge_in_region`). An under-sized ball therefore refuses (`ReplaceFaceError::MovedEdgeOffRegion`) or escalates; it never answers.

## Done when

The slide reads a certified lower bound on the dihedral's sine over the old edge's span, and the bend guard reads its largest normal curvature along the slide over that span, so the ball holds the moved edge wherever the guard passes. A row with the sine dipping along the edge: refused today by containment, served once this lands.

The kernel has no such reading today. `geom_brep::dihedral` classifies a dihedral; `topo::wedge_reach` bounds a reach, not the sine.
