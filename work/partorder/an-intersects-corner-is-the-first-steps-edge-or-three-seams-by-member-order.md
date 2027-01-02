---
id: an-intersects-corner-is-the-first-steps-edge-or-three-seams-by-member-order
kind: issue
title: A corner of an intersect of three is named by the first step's edge or by the three seams that meet there, by the order of the members
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
branch: partorder/vertices-of-the-finished-body
---

Two equal rods along z and y, radius 0.6, both turned 45° about their own axes,
and a block 4 × 4 × 2 with its bottom at z = 0.1, as one `Intersect`. Every order
builds one body, of volume 0.46295854, and the corners' names differ. The two at
(-0.5916, 0.1, 0.1) and (0.5916, -0.1, 0.1) share one tied name in each order:

- **rod, rod, block**: the seam edge of the two walls crosses the block's bottom.
- **rod, block, rod**: the three seams that meet there, bottom with wall, bottom
  with the other wall, and wall with wall, each crossing the rest.

The other pair, at (-0.5916, -0.1, 0.1) and (0.5916, 0.1, 0.1), differs the same
way, and so do the edges that end at these corners. So a reference to any of them
is lost when a member is moved in the list. Two rods 0.01 off centre do it too.
Measured on main `08169ab583` at the default ε. Scenes: `review-probes/names-12230/zn_least3.py` at `073b33a4045` on `doors/lists-keep-their-entries-review`.

The first name spells the corner as an edge that a fold step made against a face,
and the second as what meets there in the finished body. The names README gives a
union the second (N2, Vertices). Which one an intersect of several owes is this
row's to settle, and the finished body's is the one that no order moves.
