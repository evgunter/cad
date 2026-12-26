---
id: a-wall-below-the-plane-beside-the-face-is-not-read-against-the-face
kind: issue
title: A wall that goes below a planar face's plane beside the face, or crosses its rim at an edge, is refused as MayOverlap: the backstop reads its height over the whole plane
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Left by PR 11219, which reads a wall that has a touch on record by its height
over the whole plane of the face (`crates/topo/src/census/stands_on.rs`, *What
it does not read*). Where on that plane the face ends is not read, so a sound
body is refused (`Undecidable::MayOverlap`) where

- a wall goes below the plane beside the face, as a post does that stands at a
  step and runs down past it;
- a post stands half over a plate's edge: its walls touch the plate's side at
  the one point where the rim crosses the edge, and are off the face on both
  sides of that point. No corner is on record there, so this one was refused
  before that PR too.

A post let a little into a riser and one only tangent to it get the same
refusal, where the first is an interference and the second a touch that could
be recorded.

## What is wanted

The section of the wall with the plane, read against the face: a run of it
inside both and not on record is a finding, a pass through or a touch.

## What it would cost, as read and not measured

1. One door serves every kind of wall: `geom_brep::pair_section`, plane
   against wall.
2. For a cylinder, a cone, a sphere or a torus it classifies the section by its
   closed form and marches nothing, but for a torus in a general pose.
3. A spline wall is the dear one: past its hull, the boundary pass and the
   regularity sweep, and the whole reading where those decline.
4. Each run of the section is then placed in both faces, code still to write,
   whose cost goes with the edges of the two.
5. It would run only for pairs that no gap parts and `touches_as_recorded`
   does not clear.

## How often it matters (2026-12-25, `4f954cdccd7`)

Over the four fast sets (`topo`, `sweep`, `editor-core`, `step-import`; the
4,893 tests that they skip are not in it), the pairs with a corner on record
whose boxes meet:

| | pairs |
|---|---|
| cleared by the old shortcut | 20 |
| cleared by the height reading | 18 |
| refused | 2 |

Both that are refused are one fixture's, whose seat is left off the record on
purpose. No sound body there is refused, and none is of the kind above.
