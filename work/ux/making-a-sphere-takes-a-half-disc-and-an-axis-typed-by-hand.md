---
id: making-a-sphere-takes-a-half-disc-and-an-axis-typed-by-hand
kind: issue
title: Making a sphere takes a half disc - no circle does, and nothing offers one
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
refs: [the-revolve-axis-is-not-drawn, 10292]
---

## Finding

From a person who was making one: "it is currently pretty hard to make a
sphere". Three things stand in the way:

1. **The axis could not be picked.** Revolve put it clear of the profile,
   and its place and heading were then worked out and typed. Clicking the
   straight side of the half disc is what they expected, and is what
   makes the ball since PR 10292 (`the-revolve-axis-is-not-drawn`). 2 and
   3 are left.
2. **A circle does not do.** A circle turned about its own diameter
   crosses its axis, which `sweep::revolve` refuses
   (`RevolveError::ArcCrossesAxis`), so the author has to know to draw
   half of one. They called it "kind of weird but maybe fine".
3. **Nothing offers a sphere.** The Add menu has no entry for one.

## What is to be decided

With the axis picked, what is left is 2 and 3: whether a full
circle about its diameter is taken as the sphere that it plainly means
(only a profile that is symmetric about the axis could be), whether the
refusal says to draw half and offers to cut the profile at the axis, or
whether the Add menu makes a sphere outright, as it makes a tube. Weigh
it again after a person has made one with the pick.

## Read 2026-12-26 (nothing run)

What the refusal says today: "dips across the revolve axis. Recourse: move
the profile clear of the axis" (`RevolveError::ArcCrossesAxis`,
`crates/sweep/src/revolve/mod.rs`). For a circle about its diameter that
advice makes a ring, and not the ball.

Can the refusal tell the sphere apart? For the arc, yes: the clearance check
in `crates/sweep/src/revolve/axis.rs` classifies whether the arc's centre is
on the axis before it looks for a crossing, and refuses from inside that
branch where the arc also crosses. `ArcCrossesAxis` carries the loop and the
segment and not that fact, so words for this case ("draw half of it") need it
carried, or an arm of its own. That is the smallest of the three choices, and
whether the whole profile is symmetric is not asked there.
