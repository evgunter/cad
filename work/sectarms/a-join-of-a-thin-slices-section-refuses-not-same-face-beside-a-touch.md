---
id: a-join-of-a-thin-slices-section-refuses-not-same-face-beside-a-touch
kind: issue
title: A slanted post through a slice some thousand eps thin that it touches from inside refuses not-same-face at the join
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## Pose

At ε 1e-9, `x` and `y` from the touch: a post of radius 0.5 m, seams at π/2, `z` from
−3 to 3, kept under `z = −0.3y − 0.7x`; and a slice of a post of radius 0.6 m, seams
at 0.7, `z` from −9.5e-7 to 1.9e-6, kept over `z = y`. The first touches the second
from inside.

- The post first: `Join(Euler(NotSameFace))` in all three ops. Main refuses it too,
  as `ClassificationInvariant`.
- The slice first: `CurvedPierceUnsupported`.

In the random set of PR 12189's review 51 operations end so: 21 at ε 1e-9, 9 at 1e-6
and 21 at 1.37e-12.

## Known

The six segments that the join matches agree with the shape: one closed run round the
slice's foot, through the touch and along the slice's slanted edge, and one across its
top. So the reading of sides looks right, and the join's surgery is where it goes
wrong. Which segment asks for the merge across two faces is not traced.
