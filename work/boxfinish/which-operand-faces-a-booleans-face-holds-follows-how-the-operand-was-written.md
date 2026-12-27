---
id: which-operand-faces-a-booleans-face-holds-follows-how-the-operand-was-written
kind: issue
title: A Boolean's face can be named for an operand face that it does not touch, or not for one that it does, by how the operand was written down
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P0
cost: M
branch: boxfinish/a-parted-piece-holds-what-it-meets
pr: 11693
---

**Found** in the review of PR 11156 (`review/join-order` at 405ff28b82, `REVIEW_FULL` and `probe/review-11156/holdings_share.py`), by comparing main at 838908d89d with PR 11167's head 3877f5d207. **Three documents whose results have the same faces on both and other `holdings`.** Main is wrong in each, and the
branch right:

- **`chain/5377`, step 7**: main names an operand face that the result face does not touch.
- **`wlong/1405`, lump ∩ slab**: main leaves out an operand face that covers part of the result face.
- **`wlong/2119`, lump ∖ slab**: the same. Between them the two faces left out cover 34% and 37% of their result faces, by sampling.

The two differ in the order that a join takes its segments in, and so in the order that cells are made. `crates/topo/src/boolean/holdings.rs` says that each reading is the geometric truth, so that the holdings do not depend on member order. **Nothing shows the branch right on other documents**: it takes another order, and that is all.

This is a wrong answer and not a refusal: a name or a colour that follows what a face holds goes to the wrong face.

**The two lumps.** The slab is `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5], and a wedge the triangle from the line `y = 2, z = 1` to the points at angle `a` and distance `q₁`, and `b` and `q₂`, over a range of `x`; the last column is the corner that its profile starts at. The wedges are united in turn.

`wlong/1405`:

| a | b | q₁ | q₂ | x | from |
|---|---|---|---|---|---|
| 225° | 270° | 0.573812157510193 | 0.6196324726454092 | 1.375 to 2.25 | 0 |
| 0° | 90° | 0.7979595442321884 | 0.5726313263367506 | 0.625 to 1.25 | 0 |
| 90° | 135° | 0.643691779602785 | 0.7549594914838972 | 0.875 to 2.25 | 2 |
| 225° | 315° | 0.6964401477507185 | 0.5544234371350262 | 1.75 to 3 | 0 |
| 135° | 225° | 0.41891212260982125 | 0.5073138727219704 | 1 to 1.375 | 1 |
| 270° | 0° | 0.4814471906776353 | 0.8462577669049854 | 0.625 to 1.5 | 2 |

`wlong/2119`:

| a | b | q₁ | q₂ | x | from |
|---|---|---|---|---|---|
| 135° | 225° | 0.48777388765792207 | 0.7135978245564274 | 1.125 to 2.125 | 2 |
| 180° | 270° | 0.5691683283771205 | 0.3490303128202796 | 1.875 to 3.125 | 1 |
| 180° | 270° | 0.6029029681566851 | 0.42362637652557145 | 1.125 to 1.375 | 2 |
| 270° | 0° | 0.7742110941646358 | 0.5477988814113551 | 0.75 to 1.875 | 0 |
| 0° | 90° | 0.7172205573476047 | 0.30772637092431476 | 0.625 to 1.375 | 1 |

`chain/5377` is on the review's branch, by its seed.

## In a document (2026-12-26)

**A document names the wrong operand face, and builds with no refusal.** Driven through editor-core at `f64`, default ε, on
the head of PR 11263 (6c1454f54e); each lump is its wedges in nested two-member unions, then `Intersect` with the slab.

- `wlong/12181`: the finished face at z = 1, y 2.000 to 2.293, x 1.875 to 3.250 is named for the slab's top and for wedge
  5's side. That side is at y 1.529 to 2.000, x 1.500 to 1.750.
- `wlong/11609`: the face at y 1.523 to 2.000, x 1.000 to 1.250 is named for the slab's top and for wedge 1's side, which
  is at y 2.000 to 2.784, on the other side of the parting's line.

## The trace

From a dump of the records of `wlong/11609`, lump ∩ slab, all on `z = 1`:

1. The merge makes one face of A's face (y 2 to 2.785) and two pieces of B's top. Its row is right.
2. An edge of the lump along y = 2 lies in the merged face, so `slit::part_riders` divides it there.
3. `name_parted` (`boolean/ops.rs`) writes the new piece as divided from the one key that the merge kept, on that key's
   side.
4. `Holdings::of_records` reads such a row as "a fragment lies inside its operand face" and does not ask the geometry.
   **That is false of a piece parted off a merged face**: it can lie in another face of the group. Here the piece is B's and
   is said to be A's.

Which key the merge kept follows the order of the cells, and so how the operand was written. By reading,
`FaceDescent::source(piece).root` is the same wrong face, and the names, editor-core's at-rest check and the n-ary fold
read the same rows. The two faces that main leaves out have the same shape (a merged and then parted face) on the branch
where the answer is right; main itself is not dumped. `chain/5377` does not show the pattern and is open.

## What was found on main (2026-12-26)

**One extrude less one box shows it.** A bar with a step at height 1 and a V-groove from below, trimmed by a box to height 1, where the groove's apex is. The trim's face and the step's top merge, and the apex parts the merged face. The half away from the step was named for the step. With a box over the block alone, the other half also lost the trim, and editor-core panicked in `one_operand_chord`.

- `wlong/1405`, `wlong/2119` and `chain/5377` are this fault too, and each names a wrong face. The trace above is right. `wlong/11609` and `/12181` are right on main, by the key that the merge kept there.
- The row of the parting's line had the fault as well, and so had the fold's lineage: a cut by two tools flush at the trim refused `CornerBound` in one order of the tools.
- Of 407 drawn operations that merge a face and part it, 403 named a face wrongly. No other of 32,418 did.
- ATREST's six `inset` documents refuse for another cause: a face that a substitution row names meets the kept one along an edge, and `region_meeting` left that open (`TouchUndecided`). Nothing is merged or parted there. They build since `a-line-that-two-turned-faces-share-is-left-open-between-its-two-copies` closed.

## The cure

The rows say where a key comes from. What the region holds is read off the finished body, where a merged face was parted, once (`boolean/descent.rs`, `PartedRegions::read`), and every reader takes it from `FaceDescent::held`.

**Done when** each face of the three results holds the operand faces that it meets in area, in every order of the segments.
