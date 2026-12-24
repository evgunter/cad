---
id: a-toruss-reflex-corner-of-a-shared-meridian-and-a-spiric-is-read-by-nothing
kind: issue
title: A torus's reflex corner of a meridian and a spiric is refused where the pair shares the meridian, though a parallel's is read as one run
status: open
opened: 2026-12-24
priority: P3
cost: S
---

## Finding

`reading_in` (`crates/topo/src/injective.rs`) reads a torus's corner of a
meridian and a spiric (a wall image) from either edge where it is convex.
Where it is reflex and the pair shares the **meridian**, the line's
reading refuses it `Structural` and nothing else is asked: its `Reflex` is
`Unread`. Beside a **parallel** the same corner is `Reflex::OneRun`, the
spiric and the parallel read as one run by the spiric (`run_from_line`).

Shared the other way, by the spiric, a reflex corner on a meridian is read
as one run already, but where the two leave the vertex on one side of it (an
angle past about three quarters of a turn), which is `Structural` too.

No body is known to want it. The donut less a rod of
`germ_torus_rods::a_rods_side_ending_on_the_donuts_seam_is_embedded_beside_it`
has the corner on the large torus face, across the seam from the sliver, and
that pair certifies: whether through the sliver's own convex corner was not
traced.

## What a fix needs

`run_from_line`'s argument written for a meridian: the run is a graph over `v`
there, and over `u` it folds back, so it is read over the one axis. The
parallel's rows, turned over.
