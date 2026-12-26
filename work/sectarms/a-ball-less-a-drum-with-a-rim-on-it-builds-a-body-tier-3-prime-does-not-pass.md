---
id: a-ball-less-a-drum-with-a-rim-on-it-builds-a-body-tier-3-prime-does-not-pass
kind: issue
title: A ball less a drum whose rim lies on it builds, at one pole, a body tier 3' does not pass
status: open
opened: 2026-12-26
priority: P0
---

Found by the review of PR 10944.

## What

The ball has radius 1, its centre at the origin and its poles on `x`. The
drum about `y` has radius `√0.91` and stands from `y` = −0.3, so its lower
rim lies on the sphere and touches it from inside. Each of these returns
`Ok` with a body that passes tier 3, and that
`validate_pseudomanifold` refuses with `BoundaryCrossesItselfUndecided`
at the rim, at ε 1e-6, 1e-9 and 1.37e-12:

| | volume |
|---|---|
| ball ∖ drum to `y` = 2 | 1.293288976 |
| (ball below 0.2) ∖ drum to 0.3 | 1.284911395 |
| (ball below 0.3) ∖ drum to 0.3 | 1.293288976 |
| (ball below 0.3) ∖ drum to 2 | 1.293288976 |

The last two refused before the join could decide a chord along the
other body's rim. With the ball poled on `y`, on `z` or aslant, every one
refuses typed, almost all as `BooleanError::EdgeInFace`: what is left
pinches at the rim, and the parting does not build that.

## Where

`crates/topo/src/boolean/slit.rs`, `holding`: whether the drum's rim lies
in the ball's face is asked at the rim's middle. With the poles on `x` the
middle is on the sphere face's own wrap edge, which reads as neither
inside nor outside, and that is taken for "not in the face". So the face
is not parted and nothing records the touch.

## A cure tried

A piece whose middle lies on the face's boundary is asked again at its
quarter points. If one is inside, the edge lies in the face and crosses
its boundary at a point no record names, and it refuses
(`EdgeInFaceGap::EndOnBoundary`). With that, no pose above returns a body,
and of some 165 others tried no answer changed. About 25 lines.

## Done when

No pole returns a body that tier 3′ does not pass. The gap should be the
one that says why, `PartsTouch`, at every pole. Building the pinched body
is `a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims`.
