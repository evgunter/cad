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

The operations below that refuse `CurvedBooleanUnsupported` build at both
cuts. The far half is the cap of volume
`π h² (3 − h) / 3`, `h = 1 − c`, and the near half is the rest of the ball.

## The whole list, by the review of PR 10944

Of the twelve operations of the ball with a half (three, both halves,
both orders), nine refuse at `c` = −0.4 and −0.999, the same as main
without that PR:

- `CurvedBooleanUnsupported`: ball ∖ near, ball ∩ far, ball ∖ far, near ∪
  ball, ball ∩ near, far ∪ ball;
- `CoincidentShell`: ball ∪ far, far ∖ ball, far ∩ ball. These three
  refuse at `c` = 0 as well, and are the same gap as
  `a-balls-two-halves-refuse-their-difference-and-their-meet`.

A quarter of a torus with the rest of that torus (the bite of
`a_bite_out_of_a_torus_unites_again`) refuses its difference and its meet
as `CoincidentShell` too.

## On main at 17b15543f9c, 2026-12-28

At c = −0.4, poled on y or on z, at the three ε, six of the twelve refuse, all
`CurvedBooleanUnsupported`: those of the first list above. The three that
refused `CoincidentShell` now answer: the ball united with its far half is the
ball, the far half less the ball is empty, and the two meet in the far half. At
c = 0 and 0.3 all twelve build at the right volume.
