---
id: a-wedge-over-both-poles-of-a-drilled-ball-refuses-with-a-side-on-the-seam
kind: issue
title: A wedge cut from a drilled ball over both its poles refuses when a side of it stands on the ball's seam
status: closed
opened: 2026-12-25
closed: 2026-12-26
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

What tells them apart is the next chord. The wedge's second side divides one of
the two pieces into two that have width, which no chord can do to an empty
piece. Traced on 19 such joins (holes in three places, wedges on either side of
the seam): the second chord divided the piece with area each time.

## Done when

The first row builds with the volume of the next two, in each member order.

## Done

The hole waits on the joiner's pending record until that chord
(`ChordJoiner::settle_ties`). Rows:
`crates/sweep/tests/a_wall_drilled_through_its_seam.rs`,
`a_wedge_over_both_poles_of_a_ball_cuts_alike` and
`two_wedges_in_one_tool_cut_a_ball_alike`.
