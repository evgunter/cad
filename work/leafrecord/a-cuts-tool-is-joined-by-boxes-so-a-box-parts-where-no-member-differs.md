---
id: a-cuts-tool-is-joined-by-boxes-so-a-box-parts-where-no-member-differs
kind: issue
title: A cut by a tool of two solids that touch just short of the target refuses a box as parted where the box is wider than the gap, though no member differs
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box]
---

**Found** driving poses for `tool_parts` (`crates/topo/src/boolean/nary.rs`), the twin of what
`two-solids-reach-for-each-other-is-parted-where-the-line-they-touch-on-moves` closed.

**The document.** Two wedges, (1.25, 1), (1.5, 0.5), (2, 1) and (1.25, 1.2), (2, 1), (1.5, 1.5), each 1 m long, touch along a
line at `x = 2`, and are united. They are cut from a slab over `x` in [2 + gap, 5], `y` in [-0.5, 2], 6 m long. Every
corner moves along `x` by `s`, so the two stand short of the slab by the gap at every member, and the cut removes nothing.

| gap | `s` ± 1e-6 | ± 1e-5 | ± 1e-3 |
|---|---|---|---|
| 1e-7 | parted | parted | parted |
| 1e-5 | certifies | parted | parted |
| 1e-4 | certifies | certifies | parted |

In one leaf, at the default ε. Each parted leaf names `solid_pair_meets_at`.

**Why, by reading.** `tool_parts` asks whether the boxes of two of the tool's solids meet in the target's
(`SolidPairs::meet_at`). The nominal's do not, and the box's do, so the box alone reads how the two stand and leaves what it
decided.

**The condition on a cure: main's choice to join two solids only where the target reaches them stays.** PR 11981 read and
joined every pair wherever the target is. The table then certified in each cell, and so did overlaps and three bars, but 28 of
90 cuts of one family that main builds were refused, and others took seconds. It was closed for that
(`a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box`).

**A lead, and not a cure.** A pair that is apart or touches is not joined on either side of the choice, so what is decided of it
can be a search's clear candidate, which leaves nothing. That part of PR 11981 joins nothing new, and the table is of such
pairs. An overlap is joined or not by the choice, so a box across it holds members with two records and may have to split.

**Beside it, not driven to a parting.** A group's pair that does not overlap skips its own union where the two boxes are
apart (`SolidPairs::apart_by_boxes`). Tried: three bars over `x` in [0, 1], [0.5, 1.5] and [1 + gap, 2], the middle one
through both, assembled and cut from a slab. The nominal does not build: no naming rule covers the seam where parts of a
tool meet. A pose needs a tool of three solids whose cut is named.

**Done when** the table certifies in each cell, and the skip has a pose or an argument.
