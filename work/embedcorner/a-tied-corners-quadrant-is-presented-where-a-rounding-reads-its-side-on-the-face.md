---
id: a-tied-corners-quadrant-is-presented-where-a-rounding-reads-its-side-on-the-face
kind: issue
title: A tied corner whose quadrant side a rounding reads on the face's side is presented as its quadrant at a vertex alone, not left to its tie
status: open
opened: 2026-12-20
priority: P3
cost: C
---


Found by `embedcorner/horns-tip-to-tip` (PR 9617), in its sweep for a
corner's side signed off an enclosure with no band; read from the code,
not measured on a body.

## What

`present_vertex_corner` (`crates/topo/src/injective.rs`) signs the
quadrant's second axis `B` against the straight edge's face side by
`enclosure_sign_as` at `self_intersection_corner`, with no band. At a
horn tier 3 tied (its two edges leaving `V` along one ray, the tie
parting the curve onto the face's side), `B` is a rounding either way:
- read across the line (`Negative`), PR 9617 answers `Local` and leaves
  the corner to the line's reading from the tie;
- read on the face's side (`Positive`), the arm still goes on to
  `present_quadrant` and presents the quadrant at `V`.

The quadrant there is sound (its own guards read the curve into it),
but it is the reading PR 9617 replaced on a plane by the wedge under
the curve (`present_plane_corner`): a horn's quadrant shares the side
across the line at `V` with a coplanar horn meeting it tip to tip, and
no plane through `V` parts the two. On the rows of PR 9617 the
Positive reading is undecided or `Local`, because the two axes are
nearly parallel and `present_quadrant` refuses them, so the line's
reading is reached. Nothing shows a body where it is reached first and
presents.

## What to do

Decide whether a tied horn's `Positive` reading should also leave the
corner to the tie's reading (as the `Negative` one does), on a plane and
on a curved chart; find a body where the order matters before changing
it. Liveness only: a presented quadrant here is sound.
