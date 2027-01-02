---
id: keplers-relation-is-spelled-out-a-second-time-in-the-closed-bound
kind: issue
title: The closed bound of a focal image spells out Kepler's relation beside the one function that forms it
status: open
opened: 2026-12-29
priority: P4
cost: E
---

## Finding

For a focal image's `β`, `e = 2β/(1 + β²)` and `√(1 − e²) = (1 − β)(1 + β)/(1 + β²)`
are formed by `kepler` in `crates/geom-brep/src/pcurve_cache.rs`, with no
cancellation near `|β| = 1`, and read outside the crate through
`FocalImage::eccentricity_and_axes`. `focal_residual` in
`crates/geom-brep/src/pcurve_cache/closed_bound.rs` carries the same relation a
second way, as the products of `1 − β·e^{iE}` over `1 + β² − 2β·cos E`. It is the
relation as a function of `E`, so it may need its own form. That was not judged.

## Close when

`focal_residual` reads the relation from its one home, or says why it does not.
