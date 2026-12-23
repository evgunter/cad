---
id: kitchen-sink-at-a-millimetre-leaves-four-pair-gaps-undecided
kind: issue
title: kitchen_sink#v18 at ± 1e-3 refuses with the leaf switch deleted, on four bool_pair_gap readings
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Left by the held-line unit (PR 10113, PR 10137), whose document this is.

**What is there** (measured 2026-12-23, one leaf, on a scratch tree: the
box-scalar leaf switch deleted, an edge's held line kept and read, a rough
form of the section edge's line). `kitchen_sink#v18` and `#v19` certify at
`± 1e-4`. At `± 1e-3`, `#v18` builds and refuses at its assembly (`Assemble`,
node 245) on four `bool_pair_gap` that the box leaves undecided and the
witness decides Negative. One of them reads `[-5.6e-7, 5.1e-7]`, against a
zero of 1e-9. Nothing else is undecided.

**PR 9982 does not cure it**: the reading is the same with that PR picked
onto the tree.

**Not known.** Which faces the four are, what makes a reading about `1e-6`
wide of a box `2e-3` wide, and whether main, with the switch, certifies this
width.
