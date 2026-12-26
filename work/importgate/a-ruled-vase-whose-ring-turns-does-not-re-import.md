---
id: a-ruled-vase-whose-ring-turns-does-not-re-import
kind: issue
title: A ruled vase whose middle section's sides turn, exported by us, does not come back: the importer builds no section of two spline walls where they are tangent
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
pr: 11543
branch: importgate/turned-ring
---

Found by a review of PR 10888. No loft that main built before that PR has
such an edge, so no file that came back stopped doing so.

**The input.** A circle of six arcs, a hexagon and a square of six
vertices, all started at -135°, a unit apart, lofted at v-degree 1. At a
hexagon of radius 1.0 or 1.1 its sides turn from convex to concave between
the slab below and the slab above, so each such side is two edges with a
vertex where the two walls lie flat. At 0.5, 0.7, 0.9 and 1.6 none turns.

**What happens.** The ones with no turn go out and come back. The other two
refuse `StepImportError::NotYetSupported` at one of the pieces: the section
of the two spline walls "touches or runs along a side, or passes through a
corner, which the kernel does not yet construct", the lane of
`work/importgate/an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses.md`.
The section is a side of both walls, and at the turn the two are tangent.

A seam that turns between two walls of one slab does come back
(`crates/step-import/tests/a_turned_seam_round_trips.rs`).

**The cause.** Both walls hold the edge on a side, and the importer took an
edge for a wall's side only where it spans the whole of it, or repeats it
bit for bit as a spline. A ring's side is exported as a line, and at a turn
it is two of them, so each piece went to the section reader, which finds
the walls tangent on their sides there and stops. The seam that turns within
one slab is exported as the wall's own spline, so it always matched.

**The cure.** A piece of a side that both walls hold is described and
carried as the whole side is (`side_piece`,
`crates/step-import/src/build.rs`). A side of one wall that runs through the
inside of the other is still the section's to read.

**At ε 1e-6 the vases refused for another reason**, the ones with no turn
too. There the spline sides read as lines, and at a corner where only
spline walls meet nothing placed the vertex. It is placed at the end of the
side it stands at (`straight_iso_end`).

**Held by** `a_ruled_vase_whose_ring_turns_comes_back` and
`a_vase_whose_rings_turn_the_other_way_or_twice_comes_back`
(`crates/step-import/tests/a_ruled_vase_comes_back.rs`), and the unit test
`a_piece_of_a_side_is_an_iso_only_where_both_walls_hold_it`.
