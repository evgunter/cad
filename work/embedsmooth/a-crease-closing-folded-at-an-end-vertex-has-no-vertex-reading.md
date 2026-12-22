---
id: a-crease-closing-folded-at-an-end-vertex-has-no-vertex-reading
kind: issue
title: A crease that closes folded (wedge to 0 or 2pi) at an end vertex has no vertex reading, so it refuses as a kernel limit
status: open
opened: 2026-12-17
priority: P3
cost: M
---


## What

Under the end-crease reading put to Ev as question 4 of PR 9374, the edge reader reads a crease whose sine closes to the band at an end vertex one order down. The cosine's sign there then says how it closes. A *folded* closing (wedge to 0 or 2π: the faces' corners overlap in one tangent plane) is the vertex's tie, which `[topology.tiers]` decides at the vertex, not the edge. No vertex reading of that tie exists for an edge-end closing, so such an end refuses at rest as a kernel limit.

No body built today reaches it: both designers of the end-crease fork checked this (`work/embedsmooth/log.md`, 2026-12-17). The horn lunes run along spindle meridians, where the sine is 1. It is also the gap the 2026-12-13 wedge fork's designers named: check 4 reads no crease closing to wedge 0 at an end vertex.

## Owed

The vertex tie's reading for a crease closing folded at the vertex, at order two.
