---
id: a-wall-below-the-plane-beside-the-face-is-not-read-against-the-face
kind: issue
title: A wall that goes below a planar face's plane beside the face, or reaches it there, is refused as MayOverlap: the backstop reads its height over the whole plane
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
- a wall comes to the plane beside the face, off every seat: a groove in the
  lower part, one rim of it under the edge of a foot that stands beside it, and
  the other rim out from under it.

Two walls with a seat's plane between them are read since
`atrest/seats-that-share-a-rim` (`crates/topo/src/census/seat_between.rs`), so
a post half over a plate's edge, which was here, is quiet.

A post let a little into a riser and one only tangent to it get the same
refusal, where the first is an interference and the second a touch that could
be recorded.

## What is wanted

The section of the wall with the plane, read against the face: a run of it
inside both and not on record is a finding, a pass through or a touch.

## The groove needs no section

Learned by `atrest/seats-that-share-a-rim`, read and not built. Every point of
the groove's wall is on the plane or below it, so what it shares with the foot
is on the wall's own edges and vertices in the plane. Where those are straight
edges and vertices, the sweeps ask each of them against a flat face already
(`sweep_edge_face`, `sweep_vertex_face`), so they could be held in
`stands_on::Held` with nothing on record, as `Held::boundary` holds them
between two walls. A curved edge that lies in the foot's inside is asked by no
sweep, and would still have to be on record. In a survey of 2,100 random pairs
of parts, 226 sound ones with stepped and grooved sides stay undecided; those
looked at were of this kind, or touched with no area, or had an arc in the
outline of two flush sides.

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
