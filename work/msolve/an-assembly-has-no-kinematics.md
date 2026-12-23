---
id: an-assembly-has-no-kinematics
kind: issue
title: An assembly has no kinematics: a joint cannot be driven through its motion
status: open
opened: 2026-12-23
priority: P3
cost: X
design: true
points: 30
refs: [mates-that-need-a-numerical-solve-refuse]
---

## What

The last rung of the scope ladder, `crates/editor-core/ASSEMBLY.md:29`
(A1, rung d). A mate leaves its free coordinates to be stated, and
nothing drives one over a range or reads what the motion meets.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

What a motion is in a document is ratified, and one joint can be driven
through it.
