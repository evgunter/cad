---
id: the-march-keeps-a-state-within-eps-and-lands-with-its-doors-re-posing
kind: unit
title: the march keeps a state within eps, refuses on its residual's arm, and lands with its door's re-posing
status: closed
opened: 2026-12-12
priority: P1
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/march-state
closed: 2026-12-24
pr: 9607
---


The census's U15 (Q9, with Q12's site `ssi::certify::frame_direction` as a neighbour), on the state three designers agreed in ten rounds (`[ev]` PR 9022). That PR's second decision (a sentence in DESIGN `[tolerance.recourse]` (iv)) says which arm the march's refusals stand on.

## The state

- **The settle.** Newton keeps its lowest-residual state and stops at 1% of ε, on a stall (two rounds with no improvement), or at its cap of 8. A state is kept when its `f64` residual is within ε.
- **The refusal.** A state not kept refuses carrying its residual: undecided up to Kε, sign-certain past it. A caller such as the slab bisection reads only a sign-certain miss as "outside".
- **Deleted:** `Readout`, `SSI_QUADRIC_NOISE_ULPS` and `SSI_SPLINE_NOISE_ULPS`, `SSI_SETTLE_MAX`, the refusal before marching, `SettlingUnresolvable` and the `DOMAIN_SCALE` and `PARTNER_SCALE` endings.
- **With the door's re-posing, as one unit** (Ev on PR 8299: a charge goes with its site's re-posing): a far-placed piece is read about a point of its own, by exact subtraction, in the march's residuals and the certificate's readings. A designer measured on seven pairs at 300 to 900 m: read in world coordinates the worst state stalls at 0.5 to 4.4 times the least ε; re-posed, under 0.003 times, every subtraction exact. Measured at the admitted ε (the least, `EPS_MIN`, and 2e-12), read in world coordinates: the far spline pair and topo's wall × wall section refuse their tubes from 520 m, a plane grazing a far wall after about 30 s, and a plane across the far folded strip after about 4.5 s; re-posed, each certifies.
- **The five endings** of `SsiError::end` that stand sign-certain with no value read (`StepRefinementFailed`, `EndNotOnLocus`, `CrossingUnmatched`, `MarchShortOfFit`, the `Fit(..)` arms), against `FootPointInconclusive`'s comment that an undecided limb is no definite miss: each carries the value it stopped at and stands on its band arm, per Ev's answer on PR 9022.

## Not checked by the designers

Whether any door past a build runs a march; whether the three endings that are not settles are ever rightly definite; the door's re-posing as a whole (argued and measured in parts, not built).

## Tier

H; a dual review under `docs/SECOND-REVIEWER-PROTOCOL.md` (refusal arms and a re-posing across a whole door). Shared ground with SSIARITH and SSIEDGE (`ssi.rs`, `ssi/march.rs`).
