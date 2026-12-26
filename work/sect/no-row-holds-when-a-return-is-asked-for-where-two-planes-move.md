---
id: no-row-holds-when-a-return-is-asked-for-where-two-planes-move
kind: issue
title: topo: no row holds when a corner that two planes move together is asked whether it returns
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`corner_of_two_moves` (`crates/topo/src/replace_face.rs`) asks whether the
corner's curve comes back to the old line only where both planes, each moved
alone, would run the corner back along the other's old edge. Two mutants of
that choice pass every row they were run against, on PR 11177's head:

- asked always: `(from, |_| outward)` made `(from, |_| false)`, which should
  refuse a mixed or outward move whose curve goes back through the old line;
- asked never: the same made `(from, |_| true)`, which should place an inward
  corner past a return, where it is another corner of the two old planes.

A third mutant there passes them too: a curve read apart from the old corner
is taken all the same (`gaps_apart` of `passes_nearest` not asked), which
should refuse `PathUnread`. It needs a held wall that the shared section meets
in two components.

Run: topo's `offset_derive` and `replace_face` rows (107), and `sweep`'s
`an_offset_corner_travels_along_its_held_edge` and `shell_general_door` (18),
at 1e-9. The same mutant of the one-plane rule (`!travel.outward` dropped in
`offset_derive.rs`) fails five rows.

What would close it: one pose for each, in
`crates/sweep/tests/an_offset_corner_travels_along_its_held_edge.rs`, held to
the body cut at both planes or to the typed refusal. They need a wall on which
the curve swept by the two planes' common line crosses the old line again
before the new one.
