---
id: a-short-edge-off-a-rim-has-its-side-read-at-its-far-vertex
kind: issue
title: A short edge that leaves a junction's rim has its side of the other face read at its far vertex, in band, so no box over it certifies
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Where two faces are glued a junction and their carriers meet at the rim alone, an
edge of one face that leaves the rim leaves to that face's side of the other
carrier. The glue holds that side, and `leaves_a_rim`
(`crates/topo/src/boolean/sectors.rs`) answers by it. A sector's bound tied at
first order is read one order down before that, or beside it, by its own witness:
`Tie::descend` and `Tie::witnessed` (`crates/topo/src/bound_side.rs`) read how far
the edge's point stands from the other face's sphere or cylinder. For a short
edge that point is its far vertex, a little off the rim, and the reading is in
the band's gap.

**Seen** on a rod of radius 1 notched over 1.3 of its turn to `√(6ε)` under the
rim (7.7e-5), with a half ball on its cap. Both unions build, right, at `f64`, and
between them leave 14 `EntersRead::SectorOrder2` and 14 `BoundSideRead::WitnessSide`
open. The same rod notched 0.2 deep leaves none of either: only the two
`SectorRead::Straight` that both have. So no box over the near notch certifies.
Which sector pass asks, and whether it asks before `leaves_a_rim` or where that one
passes, was not traced. Over a box of the rod's length the near notch does not build
at all: the rod's own subtraction refuses `ResultInvalid` on a pcurve
(`EnvelopeRead::Envelope`, up to 1.5 ε), so the box needs that first.

**The end of the same edge is not asked this any more**: `off_the_rim`
(`crates/topo/src/boolean/reduce.rs`) asks of an end whether it is on the rim. The
row that holds it is `a_cut_near_the_rim_is_off_the_other_wall`
(`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`).

**Closes when** the near notch leaves open what the deep one does, at `f64` and over
a box of the rod's length.
