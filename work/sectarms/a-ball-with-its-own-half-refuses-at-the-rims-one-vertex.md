---
id: a-ball-with-its-own-half-refuses-at-the-rims-one-vertex
kind: issue
title: A ball with a half of itself refuses at the one vertex of a closed rim
status: closed
opened: 2026-12-25
priority: P0
closed: 2026-12-29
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

## Closed 2026-12-29

The pierce no longer refuses there: it mints the strut by the star's tip, as at
every other vertex. On main at 17b15543f9c six of the twelve operations
refused at c = −0.4, on either pole and at each of the three ε; the three that
had refused `CoincidentShell` were answered already. All twelve now build at
the ball's and the caps' closed volumes, at c = −0.999, −0.4, 0 and 0.3
(`a_body_cut_in_two_unites_again::a_ball_holds_each_half_of_itself`).

**Why the order decided it.** The half's round face lies on the ball's, and
where two faces share a region the table keeps the first operand's copy
(`boolean::tables::posture_lump`). So at the rim's vertex the half's round
face reads as kept, and its flat one as dropped or the other way about, in the
half ∪ ball, the ball ∩ half and the ball ∖ half: the section leaves and
arrives along the rim and a strut is owed. In the ball ∪ half, the half ∩ ball
and the half ∖ ball both read one way, nothing is cut at that vertex, and the
pose is not reached.

A torus with a quarter of itself, and with what the quarter leaves, does not
stop here: it answers in every operation and both orders with the refusal put
back too.
