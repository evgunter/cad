---
id: the-far-points-segment-is-a-faces-far-side-only-where-the-face-is-convex-at-the-corner
kind: issue
title: A drawn direction's far side is the segment joining its rays' far points, which is the face's far side only where the face is convex at the corner
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Filed from the open points of `the-links-cone-takes-the-departure-record` (PR 8333, the arm ruling), so it outlives that unit's row. `link::Dir` (`crates/topo/src/link/dir.rs`) reads a direction drawn in a wedge over `|v| / Σ(wᵢ/lᵢ)` (`geom_brep::Spread::far_side`), the distance along it to the segment joining the wedge's rays' far points. That segment bounds the face's material along the direction only where the face is convex between those rays at the corner. A face that bulges outward between them reaches farther along the direction (the extent is a bound from below, and sound); one that dents inward reaches less far, and the direction is read past the face. The base's wedges made the same premise (`FaceSector::of_face`'s triangles). Wanted: a row with a corner whose face dents between its two bounds, and either the premise stated where the wedge is minted or the extent capped by the face's own reach along the direction.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
