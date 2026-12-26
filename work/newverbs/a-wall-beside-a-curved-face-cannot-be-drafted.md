---
id: a-wall-beside-a-curved-face-cannot-be-drafted
kind: issue
title: A plane wall that meets a curved face cannot be drafted, so a part whose upright edges are filleted refuses
status: review
opened: 2026-12-23
priority: P1
cost: H
branch: newverbs/draft-curved-neighbour
pr: 11527
---

`topo::draft_faces` served a plane wall whose every neighbour, at an edge
or at a vertex, is a plane. Another refused with
`DraftError::NeighbourNotPlanar`, naming the wall, the neighbour and its
kind (`crates/topo/src/draft.rs`, `selection`). A curved face that no
drafted wall meets is served.

A wall that crosses the curved face now drafts: the face holds, and the
wall's edge on it is the section of the turned plane and the held
surface, derived as an offset derives one. What still refuses has
other rows: a wall that runs smoothly into a curved face, as into a
fillet, is part of `a-cylinder-wall-drafts-into-a-cone`, and an open section of a cone or an uncovered pole is
`a-drafted-wall-cannot-cut-a-cone-in-an-open-curve`.
