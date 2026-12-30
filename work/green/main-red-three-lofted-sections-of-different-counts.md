---
id: main-red-three-lofted-sections-of-different-counts
kind: issue
title: Main red at d27a14b18: a rectangle, a circle and a hexagon lofted as advised refuse on a wall that turns from convex to concave
status: open
opened: 2026-12-24
---


`a_loft_refusal_asks_for_what_the_loop_can_take::three_sections_of_different_counts_come_to_one`
(`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs:757`),
a slow-set row (run with `--ignore-default-filter`), is red on main
`d27a14b18` at the default eps. In the order rectangle, circle, hexagon,
as outlines, the two steps that the refusals advise are taken and the
loft then refuses: "faces meet badly at an edge (4)", the faces convex on
one side and concave on the other of a stretch of the edge. The row's
own comment picks the hexagon's size to keep clear of that refusal. When
it moved was not bisected.

Found by SECTARMS (lane `a-lofts-wall-is-its-kind`), whose branch refuses
with the same text.
