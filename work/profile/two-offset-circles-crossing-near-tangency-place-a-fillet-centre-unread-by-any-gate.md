---
id: two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate
kind: issue
title: Two offset circles crossing near tangency place a fillet centre only to u·s·ρ/h, which no gate reads
status: open
opened: 2026-12-11
priority: P3
cost: H
---


`crates/profile/src/sugar.rs` `ArcCarrier::offset_circles` places an arc × arc fillet's centre at the two offset circles' crossing (`Circles::crossings`: the radical foot, and the half-chord `h` along the normal to the line of centres). Where the offset circles cross near tangency — both clearances decided positive, but `h` small against the offset radii — the crossing is ill-conditioned: a rounding `δ` in the foot or in the clearances moves the crossing along the line of centres by about `δ·ρ/h`, so the centre is placed only to about `u·s·ρ/h` (`s` the scene's magnitude, ρ the offset radius). No gate reads `h`, so a centre can be placed coarser than ε while every decision about it clears its band.

This is the arc × arc twin of `a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md` (the same root, `√(ρ² − h²)` there), and it is not the lever the `oneround/fillet-centre` unit removed: that one was the difference-of-squares placement amplifying `u·s²/d` by `R/|ρ|`. The three designers who weighed the fillet's tangent point (`analysis/design-fork/a-fillets-tangent-point-where-its-offset-circle-shrinks-to-a-point`, rounds 2 to 4) each named this second lever and left it.

No body was met: the unit's measurement (nested arc × arc and line × arc corners, ρ from 0.1·R to its band, R from 1e-2 to 1e2, two frames 0.4 m and 500 m apart, ε 1e-6, 1e-9, 1e-12) found no verdict that differed between frames and centres that agreed to 2.5 roundings of the scene. A witness wants offset circles whose decided-positive clearances are a few Kε, with the half-chord a few ε·ρ/(u·s) or less.

Fix: decide the crossing's conditioning (the half-chord against the scene's rounding over ρ) before placing it, or read the centre from a pose that does not divide by `h`.
