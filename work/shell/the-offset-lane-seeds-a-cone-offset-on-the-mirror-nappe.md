---
id: the-offset-lane-seeds-a-cone-offset-on-the-mirror-nappe
kind: issue
title: Offsetting a cone face past its rim's station refuses as a vertex disagreement: the offset lane seeds the new rim on the mirror nappe
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by the review of SECT's PR 9984, and the same on main. The lane is
`topo::offset_derive::nearest`, not the section value, which lists both
circles.

## What

`offset_derive::section_closed` picks among a coaxial cone × cylinder's two
circles the one that passes nearest the OLD edge's middle. The move slides
the cone's apex by `d / sin α` along its axis. Once the apex has passed the
old rim's station, that middle stands on the mirror side of the new apex, and
the mirror nappe's circle can be the nearer one. The lane takes it, and the
door refuses.

**Witness.** The body of revolution of `(0.2, 0) (0.3, 0) (0.3, 1) (0.6, 1.3)
(0.6, 4) (0.2, 4)` about `y`, so a cone face with `tan α = 1` between
cylinders of radius 0.3 and 0.6. Its cone face moved by `d = −0.27` through
`topo::replace_face_offset`. The moved body exists (the rim of radius 0.3 at
`y ≈ 1.382`), and the door refuses `VertexDisagreement { gap: 0.6 }`. That gap
is the distance between the two nappes' circles, `2 · 0.3 · cot α`.

**How often.** 564 of 3,780 cone and cylinder offsets tried (`tan α` from 0.1
to 8, three radius pairs) ended in `VertexDisagreement`. They were not each
traced to this cause.

`mint-offset-ignores-cone-mirror-nappe` (closed) settled which way the cone
itself moves. It says nothing of which section circle the edge follows.

## The shape of a fix

The moved face keeps its nappe (`topo::offset_nappe::face_nappe`), so the
section's circle on that nappe is the one to follow: choose by the nappe where
the pair is a cone's, or seed the choice at the old middle carried by the
face's own move and not at the old middle itself.
