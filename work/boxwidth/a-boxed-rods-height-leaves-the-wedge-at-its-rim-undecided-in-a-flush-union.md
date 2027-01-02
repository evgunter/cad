---
id: a-boxed-rods-height-leaves-the-wedge-at-its-rim-undecided-in-a-flush-union
kind: issue
title: A rod standing flush in a rod it touches: the thicker one's boxed height leaves WedgeRead::Wedge undecided
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A rod of radius 0.25 about (0.75, 0.75), z from 1 to 1.25, in one of radius 0.75 about (0.75, 1.25), z from 1 to 1.5,
the seams of each turned (`crates/sweep/tests/a_rod_flush_in_a_rod_that_it_touches.rs`). At `f64` the union builds. With
the thicker rod's height boxed by 1e-6 either way it is refused, with one reading open:

`geom_brep::WedgeRead::Wedge`, margin `[0, 2.0e-6]`.

Every member builds. The margin's width is the box's own, and it starts at zero, so a value that moves with the height
looks to be read against itself by its bracket. That is a guess: which edge it is and what is read was not looked into.

Seen at the seams of draws 34, 59, 66 and 107 of `probe/review-11907/hunt.rs`, `RINR=1 FLUSH=1`, with the thicker rod's
height as the parameter. Before `stand_along` read the faces' pieces, the refusal was the glue's and this was not
reached.

**Closes when** the box builds with its members' record, or is left open only where they differ.
