---
id: a-prism-on-the-wall-that-two-flush-cubes-share-refuses-its-union-as-a-kernel-bug
kind: issue
title: A prism in one of two flush cubes, standing on the whole wall that they share, refuses its union as a kernel bug
status: open
opened: 2026-12-28
priority: P1
cost: M
---


The union refuses `BooleanError::SeamOrientation`, which says to a user that "the orientation chain broke — kernel bug".
The prism lies wholly in the cubes, so their union is the cubes.

**The least pose.** One operand is two unit cubes assembled, over `[0,1] × [0,1]` and `[0,1] × [1,2]`, z from 0 to 1. The
other is the prism of the same height over the triangle (0, 1), (1, 1), (0.5, 2): it stands in the upper cube, one side on
the whole wall that the two share. The cubes ∪ it refuses so, and it ∪ the cubes refuses
`Join(SectionLoopUndecided)`. Where nothing holds the prism, it stands on a
cube from outside, and both unions build.

**How often.** In 2,000 drawn documents of flush cubes and a prism in their walls (55,656 operations, with each result met
with its operands again), main at 658a3f1cde refuses 435 unions so: 57 of the drawn pairs themselves and 378 where a result
meets an operand again.

**Where.** `boolean/zip.rs`, `align`: a half-edge of the ring leaves the vertex that corresponds, and goes elsewhere than
the seam wants. What puts the two cycles so has not been traced.

**Done when** the two unions of the least pose give the cubes, or refuse by a word that is true of the document, and the
drawn set has no `SeamOrientation`.
