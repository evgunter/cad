---
id: a-cut-corners-curved-half-is-not-read-off-the-other-faces-carrier
kind: issue
title: A plane corner of a line and an arc is refused where the other face lies along the arc's end
status: open
opened: 2026-12-28
priority: P2
---

## Finding

A plane face's straight corner of a line one way and an arc the other, at a vertex the pair shares alone, is cut in two, and a half may be read off the other face's carrier (`cut_apart`, `part_or_stand_aside`, `crates/topo/src/injective.rs`). That reads the **line's** half. Where the other face lies along the **arc's** end, the pair is refused, though tier 3 keeps the fact of the arc.

The arc's half is a quadrant whose axis leans past the arc's tangent, so that the quadrant holds the arc (`LEANS`). The tangent lies in the other face's surface, so part of the quadrant is on that surface's far side in every cell, and the carrier signs no cell of it.

It is fail-closed. Measured on a fixture alone (`presentation_rows::a_line_and_an_arc_through_a_vertex_are_parted_in_the_half_over_each`, "over the arc, its own fact"). No body is known to need it. One would be the pocket of `crates/sweep/tests/an_edge_into_a_corner_is_kept_as_a_fact.rs` with the hollow wall on the arc's side of the ruling.

## Fix

Read the arc on past the vertex by its own form, as `rim_read_on` does for a corner under a straight angle and `halves_part` for a rim that is one conic, and take it for the arc's half alone. `rim_read_on` stands down here because the line is tangent to the arc read on, and not decided on the face's side of it.

## Done when

The row's "over the arc, its own fact" certifies at each turn, and a wall into the arc's half still refuses.
