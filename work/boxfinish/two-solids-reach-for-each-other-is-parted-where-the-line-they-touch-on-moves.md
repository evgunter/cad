---
id: two-solids-reach-for-each-other-is-parted-where-the-line-they-touch-on-moves
kind: issue
title: Whether two solids' boxes share more than a sheet parts from the nominal over a box in which the line that they touch on moves, so a lump met with a slab certifies nowhere
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** driving PR 11747's documents. The slab is a prism over `x` in [-1, 5], `y` in [-0.5, 1],
6 m long. Two wedges stand on the line `x = 2 + s, y = 1`, each of its corners moved by `s` too:
(2, 1), (1.25, 1), (1.5, 0.5) along 1 m of it, and (2, 1), (2.5, 0.5), (2.5, 1) along the middle
0.5 m. They are united, and the lump is met with the slab.

Over `s = 0 ± 1e-6` and `± 1e-3`, in one leaf and with sixteen allowed, the drive refuses the whole
box as `Parted` at the choice `solid_pair_within_reach` (`crates/topo/src/boolean/solid_pairs.rs`,
`SolidPairs::within`): the two solids of the result touch along the line, and whether their boxes
share more than a sheet is answered otherwise over the box than at the nominal. No decision is open.
A parted leaf is not split.

- It is the same in both orders of the operands. `slab ∩ lump` asks nothing that PR 11747 added.
- The same with (2, 1), (1.5, 1.5), (1.5, 0.5) in place of the first wedge.
- Where a wedge's end slides along the line and the line stands still, the box certifies whole
  (`crates/editor-core/tests/a_kept_edge_laid_along_its_face_is_read_over_a_box.rs`).

**Not traced:** whether the wider reading (more pairs asked) can be taken as the nominal's.

**Done when** the document certifies over `± 1e-3`.
