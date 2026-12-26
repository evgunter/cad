---
id: a-piece-in-what-a-turn-adds-past-both-walls-is-said-nothing-of
kind: issue
title: A blend says nothing of another piece that stands in what its fill adds round an outside corner, past both walls
status: open
opened: 2026-12-26
priority: P1
cost: E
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

## Owed

Once PR 11308 is on main: the turn's region is read against the body's other
pieces as every other reach is, and none of its refusals is for another piece.
Rows: the small cubes at each plan angle, both verbs, and one through a
document.

