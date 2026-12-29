---
id: a-moved-edges-region-reads-the-dihedral-at-one-point
kind: issue
title: The moved edge's region reads the dihedral's sine at the old edge's middle, not its least over the edge
status: open
opened: 2026-12-07
priority: P2
cost: M
refs: [the-offset-lane-asks-the-section-value-over-the-old-edges-ball]
---


Filed by SHELL's moved-region unit (`the-offset-lane-asks-the-section-value-over-the-old-edges-ball`).

`topo` `replace_face::moved_region` inflates the old edge's ball by twice the first-order slide `(|r_a| + |r_b|) / sin θ`, with `sin θ` read **at the old edge's middle**. The inflation is a hit-rate heuristic, not a bound: where the dihedral's sine dips along the edge below its value there, the slide at that point is larger and the ball can be short of the moved edge.

**The cylinder's residual under-reads the move.** `r` is the implicit residual at the old edge's middle (`geom_brep::implicit_residual`): `(ρ² − R²) / 2R` for a cylinder of radius `R`, at the point's axial distance `ρ`. A cylinder of radius `R` grown by `d`, read at its old wall `ρ = R`, gives `|r| = d(2R + d) / 2(R + d)`. That is `d` to first order for `d ≪ R`, and it tends to `d / 2` for `d ≫ R`. A large move off a thin cylinder is therefore read as about half itself, and its ball is short of the moved edge by about that much. A residual that reads the distance to the surface, not the implicit value, closes this.

**This costs hit rate, not soundness.** `replace_face::inside_its_reading` holds every derived section's edge, once its ends are read, inside the ball its poses were read across (`offset_moved_edge_in_region`). An under-sized ball therefore refuses (`ReplaceFaceError::MovedEdgeOffRegion`) or escalates; it never answers.

**A corner past the ball is served.** Where a corner of the moved edge lands
outside the ball, the section is read again over one that holds both corners
(`replace_face::past_its_reading`), so a loop's tip that outruns its middle
builds. An edge that bows out of the ball between two corners inside it is read
again over one that holds the edge (`replace_face::over_a_wider_ball`). What is
left is a pair with no root to place a corner by before the section is read, and
the cost of the second reading.

**Two ruled walls with a bounded section no longer use this ball**: they are read
over one that holds the whole section (`geom_brep::pair_section::whole_section_ball`).
It serves a plane beside a cylinder or a cone, walls that share a ruling's
direction, and a loop too long to march whole
(`work/shell/a-loop-too-long-to-march-whole-is-read-in-part.md`).

## Done when

The slide reads a certified lower bound on the dihedral's sine over the old edge's span, and each surface's move as a distance rather than an implicit residual, so the ball holds the moved edge over a wider range of moves. A row with the sine dipping along the edge, and one with a large move off a thin cylinder: refused today by containment, served once this lands.

The kernel has no such reading today. `geom_brep::dihedral` classifies a dihedral; `topo::wedge_reach` bounds a reach, not the sine.
