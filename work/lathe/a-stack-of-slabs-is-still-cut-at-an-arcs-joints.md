---
id: a-stack-of-slabs-is-still-cut-at-an-arcs-joints
kind: issue
title: A loft or sweep at v-degree 1 through three sections or more still cuts an arc at its joints
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-25
---

**Closed 2026-12-25.** A loft's edge ends where its crease changes sign (PR
10888), so the arm at v-degree 1 is gone: each slab holds an arc as one wall, and
the circle below builds with a turn on its inner rims. What follows is the row as
it was opened.

The rule is that a lofted arc is one wall however wide
(`crates/sweep/README.md`, "Where a loft's walls are cut").
`a-lofts-refined-arc-sub-walls-crease-between-their-sections` built it
everywhere but here, among others that have rows of their own.

**Why it was cut.** Two slabs meet at an interior section in a crease, and on an
arc round a bend that crease is concave inside the bend and convex outside.
An edge has to end where its crease changes sign, and today a loft ends one
only at a vertex of the section or at a joint of an arc. A circle of two half
turns, radius 0.3, vertex towards the bend's axis, swept round a quarter
circle through 3 stations at v-degree 1 builds with the joints cut, because
one of them falls on the change. With one wall for each half turn it is
refused `MixedDihedral` (measured,
`a_tight_bend_tube_sweeps_from_any_start`,
`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`). Turned by 45° it
is refused either way.

The surface is the same one cut or whole: a ruled wall joins the same pairs
of points whatever their weights. So what waits is the count of faces and
their names.

**What unblocked it** is
`work/loftmatch/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam.md`,
which cuts an edge at the change of sign. Then the arm at v-degree 1 in
`skin::body_walls` and `skin::skin_strips` could go.
