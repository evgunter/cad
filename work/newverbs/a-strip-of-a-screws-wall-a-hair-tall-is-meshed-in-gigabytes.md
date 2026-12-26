---
id: a-strip-of-a-screws-wall-a-hair-tall-is-meshed-in-gigabytes
kind: issue
title: Meshing a strip of a screw's wall that is 20 ε tall takes more than 10 GB at a tight tolerance
status: open
opened: 2026-12-26
priority: P1
cost: M
---


`sweep`'s test `screw_walls_cut_square::a_plane_cuts_a_wall_at_any_height`
meshes a tapped plate whose thread is cut 20 ε from a plane of its own. At
ε = 1e-9 the test's peak is 97 MB. At ε = 1.37e-12 it passed 10.9 GB in some
15 s and was stopped, or was killed by the kernel. A sample at 2.5 GB stood in
`mesh::trimmed::per_cell_candidates`, called by `tessellate_trimmed`.

It was so before threads were cut by cylinders (measured on `3d8265854cb` too,
stopped past 6 GB). Which of the test's rows it is was not isolated: the three
that stand a hair off a plane are the suspects, by their name.

A person who draws two parts nearly flush would lose the whole process rather
than get a refusal. The candidates of one cell want a bound, refused typed past it,
or cells as tall as the strip.
