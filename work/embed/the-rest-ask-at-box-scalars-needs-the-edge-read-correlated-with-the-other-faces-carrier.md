---
id: the-rest-ask-at-box-scalars-needs-the-edge-read-correlated-with-the-other-faces-carrier
kind: issue
title: The rest ask at box scalars reads the edge and the other face's carrier decorrelated, so a family's width stands between them
status: open
opened: 2026-12-20
priority: P2
cost: H
---

Found by `embed/rest-of-an-edge`'s trial wiring of the rest ask. This
row blocks the wiring: see
`the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`.

**The finding.** `sweep`'s
`self_intersection_proves_injectivity::a_box_family_holds_at_sym_interval`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:790`)
extrudes a 2 × 1 rectangle by `h` ∈ [0.99, 1.01] at `Sym<Interval>`.
Under the trial wiring it refuses `BandGap { separation: (0, 0.02) }`
at faces 1v1 and 3v1. Main holds it, by the cell walk.

**Why.** The rest reading (`part_distance::split` and
`distance_to_face`, `crates/topo/src/clearance/part_distance.rs`)
evaluates the edge's points and the other face's carrier as separate
intervals.
- At a shared end that moves with `h`, the edge's point and the cap's
  plane each carry the family's 0.02 width, and the width stands
  between them.
- So no head is decided within `K·ε + ε` from above, and the rest takes
  in the shared end.
- Its low end cannot pass the band, and the stall stop returns
  `AtBand`.
- Every member of the family has its head. The reading does not hold
  them together.

**What it needs.** A reading of the edge against the other face's
carrier that is correlated through the family's parameters, for
example read in the scalar's own lanes rather than lifted to plain
`Interval` first.

**Meanwhile.** When the rest ask is wired, it stands down at box
scalars (`Interval`, `Sym`) until this reading exists. Those pairs keep
today's reading by the cell walk.
