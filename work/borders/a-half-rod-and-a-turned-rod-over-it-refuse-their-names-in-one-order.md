---
id: a-half-rod-and-a-turned-rod-over-it-refuse-their-names-in-one-order
kind: issue
title: A sector of a rod and a turned rod that overlaps it unite in one member order and refuse for a name in the other
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## Witness

An extruded circle of radius 1, z 0 to 2, cut to a sector by an intersect with a
wedge, and an extruded circle of the same radius, z 1 to 3 (or 0.5 to 2.5, or -1
to 1), turned about the axis. In 36 poses (four turns, three sectors, three
heights), 27 refuse with the sector listed first and build with the rod listed
first:

> name emission found a kernel bug — an invariant it relies on does not hold: one
> member edge meets no face at a union vertex no seam reaches

Through Python at `f64` and the default ε, on main `2fbbdaef7aa` and on PR 11252
alike, in the same poses. A half (0 to 180 degrees) refuses at the turns 0.4, 1.3
and 2.5 rad and builds at 0. The kernel's body is sound in both orders
(`crates/sweep/tests/a_ruling_lying_on_a_wall.rs`,
`a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face`).

## Where

`crates/editor-core/src/names/emit_union.rs`, the arm that names a vertex on one
member edge by the faces of the others there. The sector's flat face ends on the
other rod's wall, whose faces there are one face with the sector's own, so no face
of another member is left to name the vertex by. Read from the code, not traced.

## Done when

Both orders of all 36 poses build with one set of names.
