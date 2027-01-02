---
id: a-crossing-a-hair-off-a-box-edge-it-does-not-cross-stalls-the-r3-one-arc-walk
kind: issue
title: A simple crossing a hair off an ℝ³ box's edge or corner that it does not cross stalls the one-arc walk
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by SECTTORUS's fix pass on PR 9541 (branch `secttorus/tilt-45-march`), which made the ℝ³ one-arc walk (`geom_brep::ssi::one_arc`'s `face_roots`) count a crossing on a box's edge, at a corner and on a cut of the walk (the fold, `one_arc/fold.rs`, and the grown piece).

## Measured

The reviews' probe of random circles (a sphere and a plane) through a boundary feature of a box, 1500 cases, on PR 9541's head: of the circles that cross a face within `10⁻¹` to `10⁻¹⁴` of the face's width from an edge (223), 21 read `None`; of those that cross an edge within that of a corner (108), 29 do. Every one of the 50 is a stalled face walk (`face_walk` stops at `EXIT_DEPTH`), not a refusal of `distinct`. Random lines (planes × planes) of the same classes read none: the walk's refusal needs curvature. No case reads a wrong count. The same cases refused before PR 9541.

## Why (read, not traced case by case)

A face piece against the edge, at the last depth, is wider than the crossing's distance from the edge, so the face's Krawczyk image straddles the edge and is never inside the piece. The fold across the edge is built only where its rays turn one way, which needs the section to cross the edge's other face with the same sign: a crossing of one face beside the edge, leaving away from the other face, builds no fold. The grown piece grows only across cuts, not across the box's edge.

## Open

Whether a fold built about a piece beside the edge but read only on the piece's own face (one sector), or a last-depth piece cut along the edge by its own distance from it, settles these, and what either costs.

**2026-12-24 (tracker clean-up): banded P3.** A typed refusal on crossings a hair off an edge, with no wrong count and no body known to meet it.
