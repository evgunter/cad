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

## 2026-12-28: a shared edge has the same width, and where it starts (EMBEDGATE)

Seven families of `editor-core` and `sweep` that main answers refuse under the
at-rest gate for the same cause, on the edge two faces *share*: read off the
other face's carrier it comes out as wide as the box. The question was asked of
every solid finished at `Sym<Interval>`, ε 1e-9, at most 2,048 pairs, on main
`5ab24b01fe` with PR 10333. Half-widths of the boxed length:

| body | 0 to 1e-10 | 1e-9 | 1e-8 to 1e-6 |
|---|---|---|---|
| upright pin, boxed radius | embedded | embedded | embedded |
| upright pin, boxed height | embedded | budget | budget |
| pin turned a generic way, boxed radius or height | embedded | budget | budget |
| pin turned 0.3, boxed radius | embedded | embedded | budget |
| bend, boxed minor radius | embedded | embedded | budget |
| bend, boxed major radius | embedded | `Departure` | budget |

The four pins read the same at 1e-4. In the turned pin at 1e-9 and 1e-4 and the
minor bend at 1e-8, `ψ` over the shared rim is ±1.0e-9, ±6e-5 and ±9e-9 in the
last cells asked, and the other faces' rates are signed at the root. No cell
narrows it, so the walk halves to its budget. The upright pin's radius is in
neither its rim's height nor its cap's plane, so nothing there has a width.
