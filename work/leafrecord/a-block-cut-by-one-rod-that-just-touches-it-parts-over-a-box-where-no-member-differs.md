---
id: a-block-cut-by-one-rod-that-just-touches-it-parts-over-a-box-where-no-member-differs
kind: issue
title: A block cut by one rod that is tangent to its side, or that cuts a tenth of a millimetre into its end, is left open over a box, though all members have one record and the same names
status: open
opened: 2026-12-28
priority: P2
cost: M
---

**Found** by the review of PR 11981, whose poses held two solids, and cut down to one rod. Main a0439cad325, one leaf, at the
default ε. In each pose six members of the box build, with one record and the same names.

| Pose | Over | What the leaf says |
|---|---|---|
| **Tangent.** A block over `x` in [-1, 0], `y` in [-0.5, 0.6], `z` in [-0.5, 1.5], less a rod along `z` of radius 0.5 about (0, 0), `z` in [0, 1]; both move along `x` by `s` | `s` ± 1e-6 | `Parted`, at `Choices` |
| **Shallow.** A block over `x` in [-1, 2.0001 + `s`], `y` in [-1, 0.4], `z` in [-0.5, 1.5], less a rod along `z` of radius 0.4 about (2.4, 0), `z` in [-1, 2] | `s` ± 1e-6 | `Undecided` |

- With the block over `y` in [-0.6, 0.6] the first is tangent to no side, and it certifies.
- A second solid that overlaps the rod changes neither. With one, the first was the same at ± 1e-5 and ± 1e-3, and the second at
  ± 1e-5.

**Not traced**: which question each leaf leaves open, or which choice the first parts at. The two may have two causes.

**Done when** both certify in one leaf over `± 1e-6`, or the row says of each what a member could answer otherwise.
