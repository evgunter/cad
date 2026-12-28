---
id: a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box
kind: issue
title: A cut by a tool of two solids that touch just short of the target refuses a box as parted where the box is wider than the gap, though no member differs
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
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

**What a cure owes.** The pair read as a candidate, clear where it is apart or touches, as in `refuse_overlaps`. Two things
differ here. An overlap does not refuse: it joins the two solids, and the fold unites them. A pair that cannot meet in the
target overlaps nowhere in it, so a member that never asks cuts by each of the two and removes the same material. That is
the argument for the material, and the names and records of the two roads are not compared. And a pair that is not decided
is let go where the two share no more than a sheet of the target (`SolidPairs::within`), so its name stays and splits the
leaf.

**Beside it, not driven to a parting.** A group's pair that does not overlap skips its own union where the two boxes are
apart (`SolidPairs::apart_by_boxes`). Tried: three bars over `x` in [0, 1], [0.5, 1.5] and [1 + gap, 2], the middle one
through both, assembled and cut from a slab. The nominal does not build: no naming rule covers the seam where parts of a
tool meet. A pose needs a tool of three solids whose cut is named.

**Done when** the table certifies in each cell, and the skip has a pose or an argument.
