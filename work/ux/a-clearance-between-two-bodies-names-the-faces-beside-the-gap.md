---
id: a-clearance-between-two-bodies-names-the-faces-beside-the-gap
kind: issue
title: a clearance between two whole bodies can name, and mark, two faces that touch the gap at a corner rather than the two that face each other
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## Finding

Found while building `a-broken-requirement-is-seen-only-on-its-own-row`,
on `test_support::two_blocks_apart`: two 20 × 20 × 10 mm blocks side by
side, 10 mm apart along `x`. `clearance(left, right) ≥ 20 mm`, asked of the
two bodies, is broken, and the pair that breaks it is the corner
`(20, 0, 10)` mm and the corner `(30, 0, 10)` mm, each named on its
block's **top cap**. The distance is right, and both points are on those
faces. But the faces that a person would call too close are the walls at
`x = 20` and `x = 30`, and the two that are marked in the picture are the
tops, which face the same way and do not look at each other.

Asked of the two walls themselves, the pair names the walls.

It was so before that row: the pair drawn while the requirement is
selected (`DocSession::witness`, `crates/viewer/src/session.rs`) names the
same two faces. It is seen more now, since the faces of a broken requirement
are marked with nothing selected.

## The choice

Every face that reaches the nearest points is a right answer to "how far
apart", so this is which of them to name: the pair whose surfaces face
each other along the gap where there is one, chosen where the pair is
made, or every face at the two points, chosen where they are drawn.
