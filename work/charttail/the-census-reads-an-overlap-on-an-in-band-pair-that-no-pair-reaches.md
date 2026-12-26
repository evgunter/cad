---
id: the-census-reads-an-overlap-on-an-in-band-pair-that-no-pair-reaches
kind: issue
title: The census reads an overlap of two aligned planes in band behind a gate that such a pair does not pass
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Where Door 1 leaves two aligned planes in band, `undecided_carriers`
(`crates/topo/src/census.rs`) asks the region door on
`CarrierPremise::InBand(Facing::Same)`, and a positive area makes the pair an
overlap, `UndecidedCarriers::Overlap`.

By reading, no pair at `f64` gets there. Door 1 is in band where the two planes'
gap over the two faces is over ε (`geom_brep::CarrierEqRead::PlaneReach`). The
region door first holds the same gap over the same two faces against a zero
band of ε/2 (`in_band_premise`, `ChartRegionRead::CarrierTilt`), and refuses.
Two blocks whose tops lie 3ε apart, over half of each other, refuse
`Escalated` on `CarrierTilt` in both orders, at ε 1e-6, 1e-9 and 1.37e-12, and
the census reports the pair as undecided.

So nothing is wrong in an answer, and the arm holds no pair that a row could
show: the facing that it hands over can be stated either way round and no row
goes red (PR 11137's review). Not looked into: two boxes, whose two readings of
one gap can differ in width.

## Done when

Either a pair that reaches the answer is a row, or the arm goes and the pair is
read as `aligned_unread` reads it.
