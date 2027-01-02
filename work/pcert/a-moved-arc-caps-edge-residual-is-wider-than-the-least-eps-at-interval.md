---
id: a-moved-arc-caps-edge-residual-is-wider-than-the-least-eps-at-interval
kind: issue
title: A swept arc prism's cap moved in at Interval refuses its edge's residual at the least ε, by rounding width alone
status: parked
blocked_on: [a-loft-of-one-arc-twice-does-not-know-its-weights-are-one]
opened: 2026-12-27
priority: P3
cost: M
---

Found by PR 11808 (LATHE), running its rows at the least ε.

## What

A prism is swept from three lines and an arc along a straight path of length one. Its top cap is moved in by 0.05 (`topo::replace_face_offset`) and its rows are completed. At `f64` this holds at every ε. At `Interval` it refuses at the least ε, 1.37e-12:

```
Pcurve { finding: Certify { error: Escalated { check: GeneralLane, sample: 3,
    margin [0, 1.739e-12], band { zero: 1.37e-12, escalate: 1.37e-11 },
    predicate: "geom_brep::EnvelopeRead::MapResidual" } } }
```

| ε | cap in by 0.05: upper end of the residual | cap in by 0.25 | cap not moved |
|---|---|---|---|
| 1.37e-12 | 1.74e-12, refuses at sample 3 | 1.51e-12, refuses at sample 3 | certifies |
| 1.8e-12 | 4.49e-12, refuses at sample 5 | 3.99e-12, refuses at sample 5 | certifies |
| 2e-12 | 4.49e-12, refuses at sample 5 | 3.99e-12, refuses at sample 5 | certifies |
| 1e-11 | holds | holds | certifies |

The lower end is zero each time and `f64` holds, so this reads as width and not as a distance. It is a loud refusal, of an enclosure of about 4.5e-12 on a body one unit across. Three stations in place of two read the same way. Where the width comes from was not traced. The arc's weight `cos(Δ/2)` is an interval at `Interval`, and the edge in the wall's chart is read by the general lane, so the wall's quotient is evaluated over an interval weight at each sample.

Before PR 11808 the move itself refused at `Interval`, so no body that built stopped building.

## Where it is pinned

Nowhere now. The prism was built by the fitted sweep, which said of a copied arc that its weights are one column, and that door is gone (LATHE, 2026-12-28). A loft of the same prism refuses the move itself at `Interval`, so this residual is not reached until `a-loft-of-one-arc-twice-does-not-know-its-weights-are-one` closes. `a_lofted_arc_prisms_cap_does_not_move_at_interval_yet` (`crates/sweep/tests/a_lofted_arcs_walls_do_not_say_their_weights_are_one_yet.rs`) then asks for the move, and meets this at the least ε.

## Done when

The cap's rows certify at the least ε.
