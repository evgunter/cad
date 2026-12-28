---
id: a-piece-in-what-a-turn-adds-past-both-walls-is-said-nothing-of
kind: issue
title: A blend says nothing of another piece that stands in what its fill adds round an outside corner, past both walls
status: closed
opened: 2026-12-26
priority: P1
cost: E
closed: 2026-12-26
pr: 11151
---

## Finding

Two concave edges that turn round an outside corner, filled by one request: a
boss's two base edges on a plate. Another piece of the assembly that lies past
the planes of both walls, in what the fill adds between them, is said nothing
of. At plan angles 0.95, 1.024, 1.3 and 2.0, small cubes wholly in the fill are
silent there, 14 of 508 (`small_cubes_in_a_turns_mitre_are_said` on
`bypiece/review-11151-c9f27`).

Each band's reach ends at the plane of the other's wall (`straight_reach` in
`crates/sweep/src/blend/reach.rs`), and there the two bands run on to their
mitre. So that wedge is in no reach's box, and no face in it is read. A feature
of the blended solid itself in the wedge is passed over in the same way, on main
too: PR 11308 (BAND) cures that by a region of its own for the turn.

## The cure

PR 11308 gave the turn a region of its own (`turn_reach` in
`crates/sweep/src/blend/reach.rs`), for a filled corner that points out as for a
cut one that points in, and it is read against the body's other pieces as every
other reach is.

Rows: `a_cube_past_both_walls_of_a_turn_is_said` and
`a_blocks_corner_past_both_walls_of_a_turn_is_said`
(`crates/sweep/tests/what_a_band_adds_is_read_whole.rs`), and through a document
`a_block_past_both_walls_of_a_filled_corner_overlaps_the_fill`
(`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`).
