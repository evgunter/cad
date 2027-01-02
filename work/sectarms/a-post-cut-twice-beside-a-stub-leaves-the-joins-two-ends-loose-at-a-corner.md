---
id: a-post-cut-twice-beside-a-stub-leaves-the-joins-two-ends-loose-at-a-corner
kind: issue
title: A post cut by two planes beside a stub it touches refuses the union with two loose ends, where its corner lies on the stub's wall
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## Pose

At ε 1e-9, `x` and `y` from the touch: a post of radius 1.5 m on `x < 0`, seams at
π/2, `z` from −3 to 3, kept under `z = y + 0.4x` and over
`z = −0.3y − 0.7x + 9.5e-7`; and a stub of radius 1.5 m on `x > 0`, seams at 0, `z`
from −1.9e-6 to 9.5e-7. They touch along the ruling through the origin.

- `A ∪ B`: `Join(UnpairedLooseEnds { count: 2 })`. `B ∪ A`: `CurvedPierceUnsupported`.
- A second pose refuses so in both orders: a post of radius 0.5 m over `z = −2y + 1.9e-6`
  and under `z = 2y − 0.7x`, beside a stub of radius 1.5 m, `z` from −7.6e-6 to 3.8e-6,
  the whole turned off the axes. Its differences and its `∩` build.

Met in 6 of 38,400 operations of PR 12189's random sets, at 1e-9 and 1.37e-12. Main at
eac1f04f501 refuses the same 6 the same way.

## Known

The post's two cuts and its wall meet at a corner, which lies on the stub's wall within ε:
in the first pose 7.3e-7 m from the touch and 1.8e-13 m off the post's tangent plane there.
It is the op's one record (`VertexAOnFaceB`), and both its ends are loose. They run along
the post's two slanted edges, inside the stub's wall. No vertex pair is crossed and no
touch abstains, so `TouchEndsBesideEdge` has no part in it.

One record's two ends have nothing to pair with but each other, so either the corner does
not cross the stub's wall, or the records where the two edges leave it are missing. Which
is not traced.

## Done when

Each op of both poses gives its volume, in both orders, at three ε.
