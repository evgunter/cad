---
id: a-cut-refuses-where-the-union-of-its-tools-far-solids-does
kind: issue
title: A cut refuses where the union of two of its tool's overlapping solids does, though the target is nowhere near the overlap
status: open
opened: 2026-12-27
priority: P2
cost: M
---

A cut's tool is united wherever its solids overlap (`[topo.cut-material]`, `crates/topo/README.md`), so that the cut's names
do not turn on where the target stands
(`a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box`). Where that union refuses, the cut refuses
`ToolFuseRefused`, and it built before if the target was away from the overlap.

**How often**: 2 of 3,500 drawn cuts by two or three assembled solids, which all built before. None of 1,500 of bricks and
wedges in general position, none of 500 with rods and balls, and 2 of 1,500 whose corners are whole numbers. Both are a wedge
whose ridge edge lies along two flush bricks that overlap, and both refuse with
`Touch`, an edge against an edge:

- [1, 2] × [3, 4] × [4, 5], cut by [0, 2] × [4, 5] × [0, 4], [0, 1] × [3, 5] × [3, 4], and the wedge along `y` over [2, 5]
  with its ridge at (0.5, 4) and its top corners at (0.2, 4.5) and (0.8, 4.5);
- [1, 2] × [2, 3] × [3, 4], cut by [0, 3] × [2, 3] × [3, 4], [0, 4] × [0, 3] × [1, 4], and the same wedge over `y` in [2, 4].

By construction: two bricks twelve ε into each other, whose union refuses
(`a_pair_that_meets_outside_the_target_is_read_as_one_inside_is`, `crates/topo/tests/a_boolean_of_overlapping_solids.rs`).

Not `a-union-on-a-rim-that-two-sheets-hold-refuses-at-the-role-read`, by the words: that union refuses `SectionLoopUndecided`
at the join, and these refuse the touch of two edges. Neither was traced to one cause or two.

**Ways.** The union that refuses is the thing to cure, one refusal at a time. Or the reach becomes a decision on the record
(the target apart from the two solids), asked only where the union refused, so that a box across it splits.

**Done when** the two draws build.
