---
id: a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box
kind: issue
title: A cut's tool is joined only where its solids' boxes meet in the target, so main certifies a box over members whose cells have other names, and a cut's names move as the target does
status: closed
opened: 2026-12-27
priority: P0
cost: M
closed: 2026-12-27
---

**A box certifies over members that name their cells otherwise** (main c5a3ad92638). A bar over `x` in [0, 3], `y` in [0, 1],
`z` in [0, 1], and a prism (2, 3), (2.6, 0), (4, 0), (4, 3) over `z` in [0.25, 1] overlap, and are assembled. They are cut
from a block over `x` in [-1, 2.0001], `y` in [-0.5, 0.5], `z` in [-0.5, 1.5], which moves along `x` by `s`. The block is
0.4 clear of the prism, and its box meets the prism's at `s = 0` and not past `s = -1e-4`. Over `s = 0 ± 1e-3` the drive
certifies one leaf. At `s = -1e-3`, 9 of the cut's 51 names are not the nominal's, and the names stand in another order.
The same at ± 1e-4 and ± 1e-2 with the block's end 1e-5 and 1e-3 past.

**The same with no box.** A document whose target grows by a tenth of a millimetre towards a far overlap has other names on
the faces of its cut, which its references hang on. No decision of the cut turns.

**Why.** `tool_parts` (`crates/topo/src/boolean/nary.rs`) joined two overlapping solids of the tool only where their boxes
met in the target's. Joined, a side that the two share is one face of both (`Merged`). Apart, it is the one's that the
target reaches. Of 12 poses with the overlap out of reach, all have the same material by both roads. The names differ in the
5 whose solids share a flush side.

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
