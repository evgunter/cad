---
id: a-ball-halved-by-a-tilted-plane-through-its-own-pole-refuses-its-own-union
kind: issue
title: A ball halved by a tilted plane through its own pole or across its wrap edge refuses its own union
status: open
opened: 2026-12-26
priority: P1
---

Found by the review of PR 10944.

## What

The unit ball about the origin is cut by a plane through `(1, 0, 0)` whose
normal is `y` turned by 0.5 about `z`. Its two halves build, and refuse
their union in both orders, at ε 1e-6, 1e-9 and 1.37e-12:

- poled on `x`, so that the plane goes through a pole:
  `OneRecordUncertified`, its cause `DescriptionUncertified` with
  `NoGeneralLane { chart: Sphere, carrier: Circle, gap: Pose { channel:
  Azimuth } }`, or an escalation of the general lane in one order at 1e-6;
- poled on `z`, so that the plane crosses the wrap edge at `(1, 0, 0)`:
  `Escalated { decision: Corner(Straight) }`, a margin of √2 rejected.

Poled on `y` or aslant they unite. So do halves cut by a plane that goes
through both poles, and every cut that meets neither a pole nor the wrap
edge aslant. The same answers come at `(0, 1, 0)` with the poles on `y`.

The four unions at a pole (two orders, two poles) refused
`SectionLoopUndecided` until the join could decide a chord along the other
half's rim. They now refuse as a limit
(`EulerOpError::past_the_class_reading`; pinned by
`a_ball_halved_aslant_through_its_own_pole_is_not_built_yet`,
`crates/sweep/tests/a_body_cut_in_two_unites_again.rs`).

## Where

Not traced. In the first, a circle that runs into a sphere's pole has no
azimuth there, and the edge is asked to certify its chart image over it.

## Done when

The halves unite in both orders at both poles, with the ball's volume.
