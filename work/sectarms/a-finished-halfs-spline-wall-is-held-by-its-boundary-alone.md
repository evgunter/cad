---
id: a-finished-halfs-spline-wall-is-held-by-its-boundary-alone
kind: issue
title: The split's finish holds a spline wall to its side by its boundary, so a loop the reduce misses finishes
status: open
opened: 2026-12-24
priority: P2
cost: M
---

The split's finish says that each half holds only cells in its closed
half-space (`held_in_half_spaces`, `crates/topo/src/splitting/finish.rs`).
A spline wall passes as soon as one vertex or one edge's middle of it is
decided off the plane (`bounded_off_plane`), its other side unmeasured. So
the reduce's reading of a section loop inside a wall
(`splitting::wall_runs`, `clear_of`) is the only guard: with that reading
defeated, a wall that bulges 1e-3 across the plane finishes.

The wall's whole net cannot say it, since both halves keep the operand's
net, which stands across. What could: the section value's own loops asked
of the finished half's wall, or the hull of the net cut to the half's trim.

A reader of a spline wall against a plane exists since
(`one_side::lowest`, `crates/topo/src/census/stands_on/one_side.rs`), and it
can't be asked as it stands. A half's wall runs past the plane right beside
its section edges, and the reader stops at the first corner of a cell past
the plane that it can't place against the trim, so it says "not shown" of
sound halves. What it lacks is an answer "a point inside the face is past the
plane" that a corner not placed doesn't end, with a bound on the cells beside
the section edges.
