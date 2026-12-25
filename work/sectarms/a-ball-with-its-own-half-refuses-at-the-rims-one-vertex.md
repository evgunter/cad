---
id: a-ball-with-its-own-half-refuses-at-the-rims-one-vertex
kind: issue
title: A ball with a half of itself refuses at the one vertex of a closed rim
status: open
opened: 2026-12-25
priority: P0
---


Found while building the union of a cut ball's halves
(`a-ball-cut-by-a-plane-refuses-its-own-union`).

## What

The ball and its halves are those of
`a-balls-two-halves-refuse-their-difference-and-their-meet`. At `c` = −0.4
and −0.999, the ball less its near half, the ball met with its far half,
and the ball less its far half refuse
`CurvedBooleanUnsupported { kind: Sphere }`, at ε 1e-6, 1e-9 and 1.37e-12.
At `c` = 0, 0.3 and 0.9 all three build.

At the refused cuts the rim is one closed edge with one vertex, inside the
whole ball's face. At the others it meets the ball's wrap edge.

## Where

`crates/topo/src/boolean/vtxfac.rs`, the pierce's strut: it refuses where
`insert::strut_at_closed_edge` answers that a germ runs along a closed
edge at its lone vertex, read by a print at the refusal at −0.4. The comment there says
that no row reaches the pose and that an answer needs one, with an oracle
that does not read the tip.
`the-planner-walks-a-closed-edge-pose-the-pierce-refuses` holds the policy.

## Done when

The three operations build at both cuts. The far half is the cap of volume
`π h² (3 − h) / 3`, `h = 1 − c`, and the near half is the rest of the ball.
