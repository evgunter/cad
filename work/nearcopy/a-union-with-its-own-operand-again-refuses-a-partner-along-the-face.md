---
id: a-union-with-its-own-operand-again-refuses-a-partner-along-the-face
kind: issue
title: A solid whose edge ends part way up another's wall refuses PartnerAlongFace when it meets their union again
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** in the comparison of PR 11263 with main, on `ring_hunt corners 171`
(the review's generator, on `review/ring-goes-with-its-partner`), at `f64`,
default ε.

**The document**: `lump`, seven small prisms on one grid united one at a time,
some touching the last along an edge or at a corner; `plate`, a block less two
such cells; and `x = lump ∪ plate`, which builds (V 15.264529, 20 faces). Then
each of `x` with `lump`, all three operations both ways round, refuses
`PartnerAlongFace`: a vertex of `x` whose partner stands along a face of the
one plane both have there. `lump` is inside `x`, so the answers are `x`,
`lump`, nothing and `plate ∖ lump`.

**Main cannot be asked.** It refuses `EdgeInFace` at the plate's first cell, so
its later steps are of another plate, and with that one they build. PRs 11156,
11167 and 11263 build the cell. Whether the refusal follows the order of an
earlier join, as
`a-difference-taken-in-another-order-meets-its-own-operand-as-a-coincident-shell`
does, is not read.

**Done when** the six operations build, or the refusal is shown to be owed.

## Read (2026-12-27)

**No order of a join does it, and two prisms are enough.** One prism's upright edge lies in the taller one's wall and
ends part way up it: a square `[0, 1]²` of height 1, and beside it the diamond about `(1.5, 0.5)` from 0.5 up to 1.
Their union touches itself along that edge. The operand's corner at the edge's end then touches the union's wall and
pairs with its own copy in the union. Of the 1,296 pairs of
`a-difference-taken-in-another-order-meets-its-own-operand-as-a-coincident-shell`, 32 are of this shape, and each
refuses all six operations of the union with that operand: 192 of 34,944.

**The side is read, and a guard after it refuses.** `vtxfac::partner_side` reads which side of the wall the partner
lies on. The reduction then refuses (`boolean/mod.rs`, `along`) where any pair of the two corners' sectors reads all
four bounds on, as the two copies' faces do.

**With the guard lifted, in a throwaway build, all 192 build and no volume is wrong.** Names were not compared.
On drawn documents lifting it is not enough. On main 1,368 of 43,476 operations of lumps of small prisms with their own
operands refuse so (`corners`, 1,500 documents), and 691 of 40,944 of plates with holes (`holes`). Of the 1,368:

| with the guard lifted | |
|---|---|
| build, or are empty, with no volume wrong | 650 |
| refuse `PartnerAlongFace` still, by `partner_side`'s own arms | 618 |
| refuse as a broken invariant (`ClassificationInvariant`) | 54 |
| refuse `CoincidentWedges`, `ResultInvalid` or `SharedVertexCrossings` | 46 |

`corners/171`, this row's pose, stops at `CoincidentWedges` in one of its six operations. So the guard does hold something back.

**It waits.** The pair that the guard asks of comes from `sectors::pair_search`, which is to be read on a point's true
arcs (step 2 of `probe/briefs/design/what-a-point-holds-decision.md` on `boxfinish/briefs`). What the guard is
owed for is to be asked again on that.
