# The recount under the read as signed (after your full report of 22:28Z)

Your full report is received and its counts are going to Ev as counts under the earlier, stricter wording. It does not carry what `briefs/mesh-boundary-counts.md` gained at 21:14Z and 21:55Z (item 7, and "the read as the designers finally signed it"): read those two added sections now. Confirm receipt in one line. Scratch only, as before.

## The read as signed

Per solid, corners matched by coordinate:
1. every edge is used as often one way as the other (an edge may carry four triangles; a triangle with two corners at one coordinate contributes edges that cancel themselves, so it is not by itself a failure);
2. every point off the mesh winds 0 or 1 about it;
3. along each triangle the mesh winds 1 just behind and 0 just in front.
A touch (along a line or at a point, off any shared edge or corner) passes. A crossing fails 2. A sheet counted twice fails 3.

## What is wanted, in this order; send each as it is done

A. **Every at-rest mesh your prototype refused, re-read under the read as signed**, on f32 and on f64, one line each with which part fails or "passes": the thin rod (4 δ); `crossing_rods_keep_no_side_a_neighbour_can_make` δ 0.5; `round_inputs_never_refuse` ×3; the cone through its apex ×2; the three cusp bodies down the ladder. For each of the five f32-only ones say what the narrowing did (which points moved onto or through what, by how much, at what coordinate magnitude) and whether what the prototype called a crossing is a touch or a true crossing of interiors.
B. **The 137 f64-only crossings (134 at rest)**: under the read as signed, how many remain refused on f64, and a classification of all of them by cause (not one opened and a guess): the depth of the crossing against the coordinates' rounding, and which fixtures.
C. **Item 7**: the two `sweep` rows' bodies (`short_arcs_at_a_crescents_tip`, `short_arcs_at_a_turned_tip_at_the_finest_band`) and your three cusp bodies: in the body, what the four-triangle line is (two edges between one vertex pair? how many faces at it?), whether the body holds a contact record for it (`AtRestBody`'s records), and which gate path admits it (tier 3's coincidence reading in `topo`: name the function). `docs/DESIGN.md` `[open.self-contact]` says a solid touching itself by "a slit or a keel along a line" refuses typed at the gate; these do not. I need the facts to file it on `topo`'s slate.
D. **What the STL writers hold**: do the ASCII and the binary writer in `crates/stl` write the same coordinates (f32 both, or f64 digits in ASCII)? If they differ, the totals of A and B for each.
E. The whole-suite totals of items 1 and 2 again under the read as signed (the table as before, with both wordings side by side).

At most 70 lines in all; A and C first.
