---
id: a-loose-spline-peg-in-a-round-bore-is-not-certified-apart
kind: issue
title: A loose spline peg in a round bore is not certified apart: the census cannot say it touches nothing, and an op that joins it to its block refuses
status: open
opened: 2026-12-25
priority: P2
cost: H
refs: [a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record, a-spline-boundary-edge-drops-a-faces-depth-cover]
---

Found on `scalar/a-curved-seat-is-not-joined` (2026-12-25), from a run probe.

A lofted peg of radius 0.3 (`Nurbs` walls, `z` −0.5 to 1) stands in a round
bore of radius 0.4 through a block `z` 0 to 0.5. The two share no point.
Nothing certifies it, for two pairs of faces:

- **The peg's wall and the block's top.** The wall crosses the top's plane,
  inside the hole, so no plane parts the two.
- **The peg's wall and the bore's.** The wall's control net reaches past the
  bore's radius, so its cover does not part the two in depth, and Door 1 has no
  reading of a spline against a cylinder (`PairUnread::OutsideInventory`).

`census::face_pair::faces_parted` answers both, for the at-rest census's
proximity arm and, since that branch, for the result gate
(`crates/topo/src/boolean/ops.rs`, `Held::joined`). So the peg and the block as
one operand read `CensusUndecidable` at rest, and an op that joins the two
refuses `JoinedRestUnread`. The pin of the same radius with a cylinder's wall
validates and joins.

**2026-12-26, with a lofted half circle as one wall (PR 10996).** The wall's net
is nearer its circle than the quarter walls' was, and the peg of 0.3 is parted
from the bore by it: it validates and joins. One of 0.39 is not. The two
readings above are as they were.

## An idea, not measured

Cut the wall's net at the parameter lines a few times. A piece of a circle's
net stands past the circle by a part that falls with the square of the piece's
turn, so a few cuts part the wall from the bore in depth. Clip the wall to the
band of heights the plane's face can reach, and the piece left lies inside the
hole's boundary, which the in-plane reading already reads for a planar face.

## Done when

The loose peg of 0.39 in its bore validates, and an op that joins the two builds: the
second half of the row
`crates/sweep/tests/an_op_never_joins_two_pieces_that_rest_on_each_other.rs`
(`a_spline_peg_in_its_bored_block_joins_where_its_net_stands_clear`) turns over.
