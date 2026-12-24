---
id: making-a-sphere-takes-a-half-disc-and-an-axis-typed-by-hand
kind: issue
title: Making a sphere takes a half disc and an axis typed by hand
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
refs: [the-revolve-axis-is-not-drawn]
---

## Finding

From a person who was making one: "it is currently pretty hard to make a
sphere". Three things stand in the way:

1. **The axis cannot be picked.** Revolve puts it clear of the profile,
   and its place and heading are then worked out and typed. Clicking the
   straight side of the half disc is what they expected.
   `the-revolve-axis-is-not-drawn` holds this, and its design is
   settled.
2. **A circle does not do.** A circle turned about its own diameter
   crosses its axis, which `sweep::revolve` refuses
   (`RevolveError::ArcCrossesAxis`), so the author has to know to draw
   half of one. They called it "kind of weird but maybe fine".
3. **Nothing offers a sphere.** The Add menu has no entry for one.

## What is to be decided

Once the axis can be picked, what is left is 2 and 3: whether a full
circle about its diameter is taken as the sphere that it plainly means
(only a profile that is symmetric about the axis could be), whether the
refusal says to draw half and offers to cut the profile at the axis, or
whether the Add menu makes a sphere outright, as it makes a tube. Weigh
it again after a person has made one with the pick.
