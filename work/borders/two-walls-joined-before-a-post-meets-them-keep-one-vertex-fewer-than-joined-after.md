---
id: two-walls-joined-before-a-post-meets-them-keep-one-vertex-fewer-than-joined-after
kind: issue
title: Two walls that a post touches where they join have one edge at the top or two, by the order of the union
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Found by the review of PR 12180 (its scene `walls2`), and on main alike. Four members, each
over x × y × z:

- `w` = [0, 4] × [0, 2] × [0, 3] and `v` = [0, 4] × [2, 4] × [0, 3], two walls flush at y = 2;
- `p` = [0, 6] × [0, 4] × [-1, 0], the plate under both;
- `t`, z 0 to 3 on the square (4, 2), (5, 1), (6, 2), (5, 3), a post whose corner touches
  the walls where they join.

The kernel's fold of the union, in all 24 orders, on main (run 52643512233):

| last member | orders | vertices | edges | faces |
|---|---|---|---|---|
| a wall | 12 | 21 | 33 | 14 |
| the post | 6 | 20 | 32 | 14 |
| the plate | 6 | 20 | 31 | 13 |

The last line is the plate's top in one, which PR 12180 cures: with it those orders give
20, 32 and 14. The first line is this row.

The extra vertex is at (4, 2, 3), the walls' top at the post: the top edge of the joined
wall is two edges where a wall comes last and one otherwise, and the names differ with it. The
same two faces lie on both sides of it, so maximal edges (`crates/topo/README.md`) ask for
one edge, and `[operations.operators]` for one answer in every order. The post's own corner
at that point is another vertex, and the touch a record.

Not traced: likely the join leaves a vertex that a record names, and the post's record
names the wall's corner only where the two walls are not yet one.
`a-groove-along-a-slots-wall-leaves-two-more-vertices-when-the-slot-is-cut-first` is of the
same kind, by a cut.

## Done

When the 24 orders give one body, with the walls' top one edge.
