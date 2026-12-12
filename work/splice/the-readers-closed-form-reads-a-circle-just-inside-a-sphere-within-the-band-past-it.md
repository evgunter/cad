---
id: the-readers-closed-form-reads-a-circle-just-inside-a-sphere-within-the-band-past-it
kind: issue
title: The within-band reader's closed-form stage reads a circle 1.005ε inside a sphere of radius 100ε within the band: the first-harmonic constant is the linearized residual, which under-reads the distance inside a sphere
status: open
opened: 2026-12-11
priority: P2
cost: M
---

Filed by SSIEDGE's `the-ssi-searchs-limb-1-reads-the-linearized-residual-not-the-within-band-readers-measured-miss` from the second direction of its measurement (2026-12-11).

## Finding

Measured: a sphere of radius `R = 1e-4` about the origin, its equator pulled in to radius `R − d`, band `Band::new(1e-6, 1e-5)`. At `d = 1.0001ε, 1.001ε, 1.003ε, 1.0049ε` (every point of the circle `d` from the sphere, past the band's zero) `within_band::read(.., Limb2Locus::Carrier, ..)` answers `Within`, its margin the linearized residual (`-9.9985e-7` at `d = 1.0049ε`); the search's limb 2 on the same carrier (`ssi::certify::analytic_limbs`) escalates on the measured value at a break (`ssi_hull_value`, `1.0049e-6`, in the gap). At `d = 1.006ε` the reader too reads the gap.

The stage that answers is the reader's closed form (`within_band::closed_form_lies` → `curve_face::pose::harmonic_constant_as`, the conic × quadric first-harmonic constant; the circle × torus coaxial constant `curve_face::circle_torus::coaxial` reads `implicit_residual` the same way). Its constant is `implicit::implicit_residual`, `(|p − c|² − R²)/2R = d·(|p − c| + R)/2R`, whose factor is below one inside a sphere, a wall or a tube, so a constant read Zero there is a distance up to `ε·(1 + ε/2R)`: the stage proves *within* only to first order. The sliver is `ε²/2R` wide, so it is reached only where `ε/R` is not negligible (here `1e-2`).

## What would close it

The closed forms answer *within* on a quantity bounded below by the distance (the constant over the metres conversion's upper end at the circle, as `pcurve_cache::projected::distance_floor` reads it, or the constant decided against a band narrowed by the factor), or the stage is argued sound where it reads and the argument written there.
