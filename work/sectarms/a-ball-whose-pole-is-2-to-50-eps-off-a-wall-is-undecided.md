---
id: a-ball-whose-pole-is-2-to-50-eps-off-a-wall-is-undecided
kind: issue
title: a ball whose pole is tilted 2 to 50 ε off a wall's ruling refuses every op, typed
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart` (PR 10689, 2026-12-24). A post
of radius 1 and height 2 about `y`, and a ball of radius 0.2 centred on its
wall at `(1, 0, 0)`, its pole tilted from the ruling toward the wall's
normal; all three operations, both orders.

At 1e-9, 1e-6 and 1.37e-12 alike, and in every operation and order:

- **2 to 4.9 ε**: `ResultInvalid`, `Certify`, `Escalated` at
  `EnvelopeTerm(Fidelity)` or `MapResidual`. The ball's vertex at its pole is
  within ε of the wall, so the arc ends on it, up to ε from the pole. The
  arc's image there is over ε from the arc (1.6 ε at a tilt of 2 ε).
- **5 to 50 ε**: `Escalated` over `VertexOnCurvedFace`. That vertex stands
  between ε and 10 ε off the wall.

Up to 1 ε the bodies build. The rows are `a_rod_through_a_lofted_wall`'s
`a_ball_with_its_poles_in_the_gap_off_a_posts_wall_is_undecided`.

## Done when

The first band builds, since its vertex is on the wall; what the second owes
is the band's own question and is said here.
