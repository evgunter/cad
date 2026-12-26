---
id: a-wedge-over-both-poles-of-a-drilled-ball-refuses-with-a-side-on-the-seam
kind: issue
title: A wedge cut from a drilled ball over both its poles refuses when a side of it stands on the ball's seam
status: open
opened: 2026-12-25
priority: P1
cost: M
---


## What a user meets

A ball of radius 1 made as one full revolve, with a hole in its side, less a
wedge whose edge is the axis and which goes past both poles. With one side
of the wedge on the revolve's seam the subtract refuses
(`JoinError::RingHomingAmbiguous`, `crates/topo/src/chord_join.rs`): which
piece of the face holds the hole cannot be decided.

## Measured

`f64`, the default ε, through Python, on PR 11206. The hole is a sector from
azimuth 127 to 147 degrees, 0.2 tall about the equator; azimuths are from
the seam.

| Wedge | PR 11206 | Before it |
|---|---|---|
| 0 to 20, heights -2 to 2 | refuses | refuses |
| 5 to 25 | builds, 3.924367589 | refuses |
| -20 to 0 | builds, 3.924367589 | refuses |
| 0 to 20, heights -0.3 to 0.3 | builds, 4.055499994 | builds |

## The cause

The wedge's first side is the whole seam, so its chord divides the face into
two pieces of no area: the chord and the seam one way, and the same two
arcs the other way. `path_ring_side` gives a piece that runs back along
itself no hole (`Thin`), and here both pieces do. The one that is the whole
rest of the ball is told from the empty one only by the way its loop runs,
which two coincident arcs do not show.

What would tell them apart is the join's own reading of which side of the
seam the chord's sectors open to; it is not handed to the re-homing.

## Done when

The first row builds with the volume of the next two, in each member order.
