---
id: a-loft-that-starts-at-its-corner-edges-touch-is-undecided-at-rest
kind: issue
title: A loft cut level at its corner edge's touch builds against the brick it touches, and is undecided at rest
status: open
opened: 2026-12-29
priority: P2
cost: M
---

A square loft, corner-on, half diagonals 1.1, 1.4, 1.1, 1.3, 1.1 (v-degree 2),
cut level at its lower bulge or up to 2e-5 above it, and a brick whose near face
is the plane of that bulge. The upper part's corner stands on the face and its
corner edge leaves tangent to it.

At ε 1e-9 the union builds, an assembly with one record. At rest it leaves
`CensusUndecidable`: the walls beside the corner edge against the brick's near
face, among others. The whole loft against the same brick reads clear.

By reading, `census/stands_on.rs`: the record here is the corner's and not the
edge's, and an edge that leaves a plane at its own end that levelly is not shown
to rise, as that module's doc says of a spline that leaves the plane so.

Done: it reads clear, at three ε.
