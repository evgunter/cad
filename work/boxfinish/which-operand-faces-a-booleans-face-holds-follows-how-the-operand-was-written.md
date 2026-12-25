---
id: which-operand-faces-a-booleans-face-holds-follows-how-the-operand-was-written
kind: issue
title: A Boolean's face can be said to hold an operand face it does not touch, or not one it does, by how the operand was written down
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**Found** in the review of PR 11156 (`review/join-order` at 405ff28b82, `REVIEW_FULL` and `probe/review-11156/holdings_share.py`), by comparing main at 838908d89d with PR 11167's head 3877f5d207. **Three documents whose results have the same faces on both and other `holdings`.** Main is wrong in each, and the
branch right:

- **`chain/5377`, step 7**: main names an operand face that the result face does not touch.
- **`wlong/1405`, lump ∩ slab**: main leaves out an operand face that covers part of the result face.
- **`wlong/2119`, lump ∖ slab**: the same. Between them the two faces left out cover 34% and 37% of their result faces, by sampling.

The two differ in the order that a join takes its segments in, and so in the order that cells are made. `crates/topo/src/boolean/holdings.rs` says that each reading is the geometric truth, so that the holdings do not depend on member order. Neither order is right on every document (below).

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

## Wrong with the stack too (the last look at PR 11156, 2026-12-25)

PR 11263's head 6c1454f54e against main at 8cbdcbd95a, 53,253 operations of
new seeds (`probe/review-11156/README.md` on `review/join-order` at
f4306f3148): **main alone is wrong in 3 documents, and the stack alone in 2**,
`wlong/11609` and `wlong/12181`, lump ∩ slab. In 11609 the result face is `y`
in [1.523, 2] on `z = 1` and names an operand face that is `y` in [2, 2.785]
there, so the two meet along a line only. Of 30 drawn orders of the operation's
join, 10 give the right answer for 11609 and 6 for 12181.

**Not traced.** Which of the pair door's records is wrong, the substituted rows, the merges, or the fate cut's fragments.

**Done when** each face of the three results holds the operand faces that it meets in area, in every order of the segments.
