---
id: a-straight-edges-second-reading-off-its-planes-narrows-nothing
kind: issue
title: line_through's second reading, off the edge's two planes, narrows nothing now that a chord's direction is read as its box's exact range
status: open
opened: 2026-12-26
priority: P3
cost: E
---

`geom_brep::line_through` (`crates/geom-brep/src/certify.rs`) reads a
straight edge's direction twice at `Interval`: as its chord `b − a` over
its length, and, through `held_near`, within twice
`|(b − a) × d|/|b − a|` of a direction `d` that the edge's two planes
give (`crates/topo/src/straight_edge.rs`). The second reading was for a
vertex that slides along its edge: `b − a` is then wide, and the chord's
quotient was wide with it.

A direction is now made as each component's own range over the box of
`b − a` (`Real::unit_along`). The second reading rests on nothing but
that same box and `d`, so it holds the chord of every member of the box,
and so it holds that range. It can be narrower only by a rounding. On
the poses that a row had for it (a floor against a wall that leans, 1 m
and 10 m edges, a normal turned by 1e-4) the two readings are now as wide
as each other, 2.2e-5 to eleven digits, so the row could not fail and is
gone (`a_direction_is_as_tight_as_the_tighter_of_its_two_readings`). What
stays pinned is that the second reading loses no member's chord and never
widens it (`a_stated_direction_never_loses_a_members_chord`,
`a_stated_directions_sense_is_read_off_the_edge`), and both go with it.

So `held_near`, `line_through`'s `dir`, `UnitVec3::also_read` and
`straight_edge`'s `planes_direction` can go, and an edge's course is its
chord. What to check first: that no body's verdict moves with them gone,
at the three ε.
