---
id: one-cut-by-a-pocket-and-a-groove-names-by-the-order-of-its-tools
kind: issue
title: One cut by a pocket and a groove that reaches its floor names two rim crossings apart or as one tie, by the order of the tools
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## What a user meets

A plate cut by two tools in one `Subtract`: a round pocket, and a groove from below
whose tip just reaches the pocket's floor. A saved name of a point where the tip
crosses the floor's rim is found no more, or is found at two points, after the tools
are listed the other way round. Nothing refuses.

- The plate: the block `[0,8] × [0,6] × [0,3]`.
- The pocket: a cylinder of radius 1.5 about `(3.4, 3)`, from `z = 1` up, its seams
  turned so that the tip crosses one arc of the floor's rim twice.
- The groove: a V from below, its tip along `x = 3`, `z = 1`.

| Tools listed | The two crossings |
|---|---|
| pocket, groove | one tied name (`Inside`) |
| groove, pocket | two names (`Enters`, `Leaves`) |

Found and demonstrated by the review of PR 12287. Six of the scenes that it drew did
this, one with a square pocket and a round groove. With the tip at `z = 0.7` or `1.4`,
below the floor or above it, both orders agree. Main refused them all before that PR.

**A bore that opens into a cone, and a post** (the review of PR 12314): one cut by
the two, the post as wide as the bore, ties names in one order of the tools and not
in the other, in 11 answers. Two of them built on main before that PR, and did so
there. The scenes are drawn by `rc_fuzz` in `review/pr-12314/review_12314.rs`, on the
branch named below; its report does not say which seeds.

P1: names must not follow the order of the tools
(`crates/editor-core/src/names/README.md`, N2).

## Why

Not traced. The reviewer's probe is `review/pr-12287/review_12287.rs` on
`doors/one-member-of-a-listed-family-review`. See also
`a-third-member-that-cuts-a-notchs-tip-names-it-by-the-order`: there too a point is
named by a step of the fold.

## Done when

Both orders of the tools give one table, for the scene above and the others that the
review drew.
