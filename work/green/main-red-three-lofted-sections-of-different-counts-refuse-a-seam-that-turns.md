---
id: main-red-three-lofted-sections-of-different-counts-refuse-a-seam-that-turns
kind: issue
title: main red (slow set): three_sections_of_different_counts_come_to_one follows a loft's advice to a body the loft then refuses
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-25
---


`a_loft_refusal_asks_for_what_the_loop_can_take::three_sections_of_different_counts_come_to_one`
(`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs:831`)
fails on main at `1e9c60aa1`, run alone at the default eps. It is in the
slow set, so a PR runs it only when its diff touches the file.

The sections are `rect`, `circle`, `path`, in that order, `hole` false. Both
pieces of advice are followed, and then:

> the loft assembly refused: the lofted body is not a finished body: faces
> meet badly at an edge (4): along an edge, the faces meet at a convex corner
> on one side and a concave one on the other of the stretch of the edge from
> piece 0 at 17/256 to piece 0 at 69/1024 of its contact reading, so they turn
> tangent inside it, too near to classify.

This is the refusal of
`the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`,
which says that the test's hexagon radius, 0.7, avoids it. At this commit it
does not. The new wording speaks of a stretch between two readings where the
old one named samples, so the edge may now be read at more places than before.
That is an inference: the commit that turned the test red was not looked for.
It is still red at `179116d2c9`, where the first order to refuse is `circle`,
`rect`, `path`.

**The test is gone** (PR 10667): a loft's refusal of sections that differ in
vertex count asks for a match and advises no redrawing, so nothing is left
for the test to follow. The refusal at rest that it met is unchanged, and
`the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`
holds it. What turned the test red on main was not looked for.

## 2026-12-25 (GREEN, lane B, PR 11093)

Settled on main: LOFTMATCH's PR 10667 (merged) removed
`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs`,
since a loft now states how its sections match and advises no redrawing. The
refusal at rest that the test met is held by
`the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`. This
row closes.
