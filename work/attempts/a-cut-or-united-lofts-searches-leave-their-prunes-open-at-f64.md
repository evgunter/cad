---
id: a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64
kind: issue
title: A cut or united loft's searches leave their prunes open on the f64 record, so no leaf of a drive over it can certify
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Filed by BOXFINISH from its loft survey (`a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which has the harness and
the documents).

**What happens.** Every cut and every union of a loft that was driven leaves escalations on its `f64`
node, though the operation succeeds. A leaf certifies only where it has none, so none can, at any width.

| document | open at `f64` |
|---|---|
| a frustum loft united with a block flush under it | 152 `CompositeRead::PastTheBand`, 16 `CellRead::Excluded` |
| cut level | 4 and 4 |
| cut on a slant | 2 and 4 |
| cut upright | 2 `CellRead::Excluded` |
| united with a block through its side, or that block cut out | 2,492 `SplineRegionRead::Carrier`, 900 `PairWalkRead::{FootClear,FootPiece}`, 8 `CellRead::Excluded` |

**Traced, one of them** (by reading the code): `CompositeRead::PastTheBand` is a search's prune.
`curve_face/composite/walk.rs`, `read`, asks through `decide` whether a value is past the band, and
`clear` asks it of each coefficient of a piece. One that is in the band makes the piece not shown clear,
and the walk reads its slope or cuts it. The answer rests on what the cut pieces read, and the escalation
stays. The same `read` also reads a piece's two ends, where a value in the band does decide the road, so
the closure has two uses and only the first is a prune.

**The other two have the same shape** (read, not run): `spline_implicit/sweep.rs`, `side`, answers `None`
for an undecided cell, which is halved; and `topo`'s `spline_region.rs` keeps an undecided cell and
places its children, answering from a foot that a later cell holds.

**Beside** `a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered`, which
counts the composite walk among the walks that still log theirs. The door is `k_stats::one_sided`.

**Done** when these documents leave nothing open at `f64`. Their boxes then refuse for reasons of their
own, which BOXFINISH holds.

## Measured on the region walk (2026-12-25)

`spline_region::carrier_walk`, over a box since
`a-spline-walls-cells-have-no-size-over-a-box`, at ε 1e-9:

- **A point read in or out carries the walk's prunes**: at `f64`, on two
  walls, 189 and 521 escalations beside `In`, and 114 and 128 beside `Out`.
  Beside `Off` there are at most 5. So a leaf can rest on `Off` alone.
- **The record counts the cells**: of 286 boxes that answered with nothing
  open, 15 had a member with other verdicts, all on a curved rational wall,
  and 2 a member with an escalation. Every member answered as its box.
