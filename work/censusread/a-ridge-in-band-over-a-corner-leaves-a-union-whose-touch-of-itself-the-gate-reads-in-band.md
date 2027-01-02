---
id: a-ridge-in-band-over-a-corner-leaves-a-union-whose-touch-of-itself-the-gate-reads-in-band
kind: issue
title: A bar or a pyramid united with a plate beside a corner that its ridge passes in band refuses at the gate: whether the result crosses itself there is undecided
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Found by `splitdoor/germ-in-band` (PR 11515) on merging main at `b5d6abb9d5f`. Untraced.

A bar's ridge passes a plate's top within the band, beside a corner of the plate. The Boolean builds the body, and the finish refuses it as

    ResultInvalid { NotFinished { BoundaryCrossesItselfUndecided { witness: <the corner>, why: PieceInBand } } }

**Main refuses these by itself.** Of the third and fifth families of `analysis/splitdoor/germ-in-band/bars.rs` (`RV_SEED=5 RV_N=1000`, ε 1e-9), 42 unions refuse so on `b5d6abb9d5f`. 17 of them built at the right volume on `2630c27c998` and the other 25 refused at other readings. `RV_FAM=3 RV_ONLY=4` and `RV_ONLY=1` are two of the 42. With PR 11515 there are a few more, all of them poses that main refuses before a body is built.

**With `why: InBand`** it refuses two results that PR 11515 makes buildable: the bar less the plate at `RV_FAM=3 RV_ONLY=170`, and the union of `a reflex edge` in `topo`'s `planar_lane_rows::a_pyramids_edge_rising_off_a_face_beside_a_corner_builds`, which pins it. That row pins a union with `why: PieceInBand` too, `a notch's tip`. All three held the volume that clipping gives before the merge.

To do: read whether the touch at the corner can be decided, as two sheets that part by more than the band along the ridge's own length do, or whether the refusal is the honest answer there.
