---
id: a-flat-and-a-tiny-corner-ball-refuse-at-the-departure-at-the-least-eps
kind: issue
title: A flat and a tiny corner ball refuse Uncertified at the departure at the least eps 1.37e-12
status: open
opened: 2026-12-26
priority: P2
cost: E
---


## What

`sweep::all contact_edge_must_carry::a_flat_and_a_tiny_corner_ball_are_told_apart_past_the_depth_floor`
(`crates/sweep/tests/contact_edge_must_carry.rs:651`, from PR 10274) is red at the least ε,
1.37e-12, and green at 1e-12, on main `a3c1da3fa4f` (run locally):

    Refused(Uncertified { a: FaceKey(1v1), b: FaceKey(9v11), shared: Vertex(VertexKey(10v1)), arm: Departure, spent: Some(40) })

PR 9580 (ONEROUND) moved the least ε the gate runs from 1e-12 to 1.37e-12, and the 12-25 nightly
was the first to run it there. Pinned red at the least ε at main's reading, on GREEN's
`main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55`.

**The flat and the ball are no longer the pair that refuses** (SHELL, 2026-12-30): they are parted whole
(`injective`'s `ball_rests_on_flat`), and the walk goes on to another pair at 1.37e-12, the ball and the
round of an edge beside it, across the arc that they share. The pin says so:

    Refused(Uncertified { a: FaceKey(8v3), b: FaceKey(13v1), shared: Edge(EdgeKey(31v3)), arm: Departure, spent: Some(40) })

PR 12119 (open) reads that pair.

## Fix

Read whether the pair past the depth floor is in band at 1.37e-12 by its own sizes (then the row
says so at the least ε) or the departure stops early (then mend it). Unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1.37e-12 cargo test -p sweep --test all -- --exact \
      contact_edge_must_carry::a_flat_and_a_tiny_corner_ball_are_told_apart_past_the_depth_floor
