---
id: a-wall-beside-a-curved-face-cannot-be-drafted
kind: issue
title: A plane wall that meets a curved face cannot be drafted, so a part whose upright edges are filleted refuses
status: dispatched
opened: 2026-12-23
priority: P1
cost: H
---

`topo::draft_faces` serves a plane wall whose every neighbour, at an edge
or at a vertex, is a plane. Another refuses with
`DraftError::NeighbourNotPlanar`, naming the wall, the neighbour and its
kind (`crates/topo/src/draft.rs`, `selection`). A curved face that no
drafted wall meets is served.

The common case is a part whose upright edges were filleted before the
draft: each wall meets a cylinder it is tangent to. Holding that cylinder
and turning the wall leaves them crossing or apart, so a tangent pair
wants the blend turned with its walls, which is another question from a
wall that crosses a curved face. For the second the edge is the section
of the turned plane and the held surface, which
`crates/topo/src/offset_derive.rs` derives for the offset doors.
