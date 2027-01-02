---
id: a-chart-cut-kef-onto-a-ringed-piece-has-no-row
kind: issue
title: A chart cut's kef onto a ringed dying piece has no row
status: closed
opened: 2026-11-24
closed: 2026-12-26
priority: P2
cost: M
---

## What

`crates/topo/src/boolean/slit.rs`'s `close_cuts` moves each ring of the
dying piece onto the kept one (`ring_move_minting`) before it `kef`s a
chart cut's piece away. PR 7664's review (R1, at d8b78b203) replaced
that move with a no-op and all 150 cut-in, sphere, snowman, pip, lens
and spheres_crossing rows stayed green; R2 counted 921 `kef`s over its
probe set and found the dying piece ringless in every one. So the path
is unexercised, and the case where both pieces carry rings is unread.

## Done when

A row builds a pose in which the piece the `kef` kills carries a ring
(e.g. a ball cut by one escape circle and holding a second section
circle on the dying lune), asserts the result's rings land on the
survivor, and goes red under the no-op mutant. The site comment that
names this row then comes out.

Related, from the same review (notes, not asked here): the
`left_standing` guard (`ops.rs`) is a `debug_assert`, so a release
build that missed a piece would return a non-maximal body without a
word; and the held-key preference in `close_cuts` is pinned only by
mesher-outcome rows.

## A body reaches a ringed cut-in piece (2026-12-15, LATHE)

The tour's die with a pip moved to 0.58 cuts a ringed one-band ball at
its cut-in mef (not the kef): see
`a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune`.

## Done (2026-12-26)

A cut-in takes each of the ball's holes to the piece it lies in now, so the piece
that the `kef` kills may hold one. `sweep`'s
`a_flat_on_a_ball_leaves_its_holes_alone` is that pose: with the move a no-op the
`kef` refuses a face that still has rings, on the first hole past the cut. The
site comment is out.
