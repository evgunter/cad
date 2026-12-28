---
id: posts-that-share-their-foots-curve-refuse-at-its-nodes
kind: issue
title: Two posts that stand on one circle, or two rods mitred together on one side, refuse where both rims run along a branch through the nodes
status: open
opened: 2026-12-28
priority: P1
cost: H
refs: [pinch-carrying-machinery-valence-4, a-nodes-edge-along-a-branch-refusal-has-no-row-that-reaches-it, four-node-refusals-no-row-reaches]
---

Found by LATHE's `lathe/boolean-elliptic-wall` on 2026-12-28. **P1**: two posts
drawn from one circle and leaned apart is how a person draws a forked post, and
round pipes mitred to stand on one side of the mitre are the same pose.

## The pose

Two cylinder walls as wide as each other on meeting axes cross in two plane curves
through two nodes. **Both bodies end in the plane of one of the two curves, on its
one side**, so both have that curve for a rim, and their caps are one plane:

- round: two unit rods 0.4 rad either side of upright, above the plane that bisects
  their axes, which cuts both in one ellipse;
- elliptic: the unit circle extruded along two leans, or straight and along one.

All four operations refuse, at ε 1e-9, 1e-6 and 1.37e-12, round and elliptic alike,
pinned in `posts_that_stand_on_one_circle_refuse`
(`crates/sweep/tests/walls_as_wide_as_each_other_cross_at_two_nodes.rs`). The same
posts carried through the plane combine.

## What refuses

- **Seams off the nodes:** `NodeUnbuilt { UntaggedBoundary }`. The node lies on both
  rims, and the sweep records no vertex there: a rim that lies along the partner's
  wall is read as lying on it (`factored_crossing::lying_in_bisector`,
  `crates/topo/src/boolean/factored_crossing.rs`) and crosses nothing, so nothing
  tags the node (`node::placed`, `crates/topo/src/boolean/node.rs`).
- **A seam of each at a node:** `NodeUnbuilt { EdgeAlongBranch }`. There is a vertex,
  and the rim leaves it along a ray of the node, which `vtxfac::read_site`
  (`crates/topo/src/boolean/vtxfac.rs`) places in no sector.
- **Past those two**, read and not reached: `vtxfac::mint_node` refuses two caps in
  one plane as `CoplanarCaps`, since it orders two rims by the line that their caps
  cross in, and these cross in none.

## What the node holds

The walls stand on one side of the caps' plane. Of the node's four rays two are the
halves of the shared rim, one is the other curve going up between the walls, and
the last leaves the bodies. So a union has three edges there, the shared rim's two
halves and the curve, and each half of the foot's rim has the cap on one side and
the wall of the one post or of the other on the other.

## Done when

The five pairs of that row combine in all four ways, against the common area of two
discs at each height for the leaned posts and a closed form for the rods.
