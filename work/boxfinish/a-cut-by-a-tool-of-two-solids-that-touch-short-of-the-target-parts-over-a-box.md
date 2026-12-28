---
id: a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box
kind: issue
title: A cut's tool is joined only where its solids' boxes meet in the target, so the names of a cut move as the target does, and a box parts where no member differs
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
---

**A cut's names move with its target, with no box at all** (main f17056fb340). A bar over `x` in [0, 3], `y` in [0, 1], `z` in
[0, 1], and a prism (2, 3), (2.6, 0), (4, 0), (4, 3) over `z` in [0.25, 1] overlap, and are assembled. They are cut from a
block over `x` in [-1, 2.0001], `y` in [-0.5, 0.5], `z` in [-0.5, 1.5]. The block is 0.4 clear of the prism, and its box meets
the prism's. A block that ends at `x = 1.999` meets neither, and 2 of the cut's 51 names are others, and so is their order.
With the prism over `z` in [0, 1], 4 are. No decision of the cut turns, and a document's references hang on the names.

**Before PR 11914 it was worse** (main c5a3ad92638). 9 of the 51 names moved, and over the block's end at 2.0001 ± 1e-3 the
drive certified one leaf over members with the other names. PR 11914 names a merged face only for the solids that its region
meets. Since then none of 120 documents of this kind certifies over a member with other names, and this one does not
certify (`a-region-of-a-cut-is-left-open-over-a-box-by-two-edges-of-one-plane`). None of that shows that no such
document is left.

**Why.** `tool_parts` (`crates/topo/src/boolean/nary.rs`) joined two overlapping solids of the tool only where their boxes
met in the target's. Joined, a side that the two share is one face of both (`Merged`). Apart, it is the one's that the
target reaches. 12 poses with the overlap out of reach have the same material by both roads.

**The parting, which was found first**, driving poses for `tool_parts` (`crates/topo/src/boolean/nary.rs`), the twin of what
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

## What was done

- **Every two of the tool's solids are read, wherever the target is**, so what is one material is a fact of the tool. A pair
  that is apart or touches is a clear candidate of its search and leaves nothing.
- **An undecided pair stands as it is where the target cannot hold material of both**, as before. The boxes of a leaf hold
  every member's.
- **The union of two solids of one group that do not overlap is a candidate too.** Their boxes pass them by where they can,
  and where they do not, a union that finds no meeting leaves nothing. The finish of a solid is held for the next that asks.
- The table certifies in each cell, and so do three bars, the outer two parted by the same gaps, joined by a prism through
  both.

**What it costs**: `a-cut-refuses-where-the-union-of-its-tools-far-solids-does`, and the time of the unions. A cut by crossing
round solids far from the target took 2 to 9 s in 14 of 500 draws, where it took none.

**Still wrong: which solid's edge a kept edge is named for.** Where the two are flush on two sides, uniting them runs an edge of
each into one, which keeps the key of either. The cut's edge on the line of the bar's, from x = 0 to where the block ends,
0.4 and more short of the prism, is then named for the prism's edge, with the vertex at its end. A target past the overlap was
named so before. Now one short of it is too, where it was named for the bar's edge, the right one. Of the four prisms of
`crates/editor-core/tests/a_cuts_tool_is_one_material_wherever_the_target_is_interval.rs`, in both orders of the tool's
solids, three documents of eight are: 2, 4 and 2 of the 51 names. It is the cause of
`an-edge-a-cut-joins-from-two-of-its-tools-parts-is-named-for-one-of-them`, whose cure reads such an edge by where it lies.
