---
id: the-read-doors-cost-a-node-grows-with-the-parameters-its-expression-reaches
kind: issue
title: The read door's cost a node grows with the parameters its expression reaches, and a bracket recorded late forgets every node read
status: open
opened: 2026-12-24
---

Found by the first review of PR 9980 (its M4), and measured again in its
fix pass.

**The growth.** The door's first-order form of a node holds one
coefficient for each moving parameter its expression reaches
(`crates/geom-core/src/sym/read.rs`, `Affine`), so a node costs in
proportion to them. The review's chain of 20,000 nodes, the ends asked at
every one, took 9 times as long as with the door shut at 16 parameters, 17
at 64 and 74 at 256 (a debug build on a shared machine, so loose).

**What a document pays.** `read_door_many_parameters`
(`crates/editor-core/tests/read_door_cost_interval.rs`) drives a plate of
round holes in one leaf. A release build on an idle machine, with every
bracket read asking the door against signs alone asking it, two rounds of
three runs, seconds:

| moving parameters | signs alone | every read |
|---|---|---|
| 4 | 0.40 to 0.51 | 0.40 to 0.50 |
| 16 | 1.73 to 1.84 | 1.76 to 1.81 |
| 64 | 7.70 to 7.90 | 7.89 to 8.20 |
| 16, the last hole reaching all the centres | 1.77 to 1.98 | 1.83 to 1.88 (one round) |
| 64, the same | 8.19 to 8.75 | 8.38 to 10.50 (one round) |

The door walks about half as many nodes again there (54,628 to 83,987 at
64), and the walk is a small part of the leaf. So nothing is owed today. A
document whose every coordinate reaches hundreds of parameters has not
been measured.

**A bracket recorded late.** `Memo::forget` drops every node read when a
bracket is recorded, so brackets recorded in turn with a read after each
cost in proportion to the cube of their count (the review: 8.6 s for 50
over 2,000 nodes, 113 s for 200). The drive records them all before it
reads. Any other caller that does not is one to look for.

**Fix, if a document ever needs it**: hold a form's coefficients sparse,
keyed by parameter, and forget only the nodes that reach the parameter
whose bracket moved.
