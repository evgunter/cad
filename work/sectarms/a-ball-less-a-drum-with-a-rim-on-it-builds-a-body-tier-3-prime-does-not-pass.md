---
id: a-ball-less-a-drum-with-a-rim-on-it-builds-a-body-tier-3-prime-does-not-pass
kind: issue
title: A ball less a drum whose rim lies on it builds, at one pole, a body tier 3' does not pass
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P0
---

Found by the review of PR 10944.

## What

The ball has radius 1, its centre at the origin and its poles on `x`. The
drum about `y` has radius `√0.91` and stands from `y` = −0.3, so its lower
rim lies on the sphere and touches it from inside. Each of these returned
`Ok` with a body that passes tier 3, and that
`validate_pseudomanifold` refuses with `BoundaryCrossesItselfUndecided`
at the rim, at ε 1e-6, 1e-9 and 1.37e-12:

| | volume |
|---|---|
| ball ∖ drum to `y` = 2 | 1.293288976 |
| (ball below 0.2) ∖ drum to 0.3 | 1.284911395 |
| (ball below 0.3) ∖ drum to 0.3 | 1.293288976 |
| (ball below 0.3) ∖ drum to 2 | 1.293288976 |

With the ball poled on `y`, on `z` or aslant, every one
refuses typed, almost all as `BooleanError::EdgeInFace`: what is left
pinches at the rim, and the parting does not build that.

## Where

`crates/topo/src/boolean/slit.rs`, `holding`: whether the drum's rim lies
in the ball's face is asked at the rim's middle. With the poles on `x` the
middle is on the sphere face's own wrap edge, which reads as neither
inside nor outside, and that is taken for "not in the face". So the face
is not parted and nothing records the touch.

## Closed

No pole returns such a body. A piece whose middle lies on the face's
boundary is asked again at its quarter points (`holding`): where the face
holds one, the piece crosses the boundary where no record names the
crossing, and it refuses `EdgeInFace { gap: Unrecorded }`. A quarter point
that does not read refuses too. All four poses refuse at the pole `x`, at
the three ε
(`a_ball_less_a_body_touching_it_at_a_rim_refuses_by_the_rim`,
`crates/sweep/tests/a_body_cut_in_two_unites_again.rs`).

Main returned the first two. The last two refused there, for another
reason.

That the refusal has another name at each pole is
`a-rim-touching-a-ball-from-inside-refuses-by-a-different-name-at-each-pole`.

## The family

The review's wider set (the whole ball and its pieces cut at 0.3, 0.6, 0
and −0.4, against 19 drums, cones and lenses whose rim lies on the sphere
from inside) has 22 such bodies on main at 986323f1e8ae, all poled on `x`:
the drums above, a short drum, cones with the apex in or out, and an aslant
cone. All 22 refuse `EdgeInFace` now, at ε 1e-6, 1e-9 and 1.37e-12, and at
no pole is another body of the set lost.
