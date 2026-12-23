---
id: step-import-restates-the-cone-half-angle-convention
kind: issue
title: step-import's CONICAL_SURFACE arm restates the cone half-angle convention that geom now writes once
status: closed
opened: 2026-09-24
priority: P4
cost: E
refs: [3183]
closed: 2026-12-02
pr: 8014
branch: germ/sizes-s4
---

## What

`geom::Surface::representability_margins` (`crates/geom/src/surfaces.rs`)
computes each analytic kind's datum convention bound for the at-rest
check — for the cone, `half_angle` and `π/2 − half_angle`, both
required positive — and tier 3's check 1 reads it
(`ValidationError::UnrepresentableSurfaceDatum`,
`crates/topo/src/validate.rs`).

`step-import`'s `CONICAL_SURFACE` arm (`crates/step-import/src/entities.rs`,
`Resolver::surface`) restates the same bound as an `f64` literal,
`half_angle > 0.0 && half_angle < std::f64::consts::FRAC_PI_2`, and
refuses `MalformedRecord` on it. The two agree today; nothing keeps
them agreeing.

It is a mint-time check with a reason of its own — the apex derivation
below it divides by `tan(half_angle)` — so the refusal belongs there;
only its bound should be read rather than written. The arm checks the
angle before it has a `Surface` to ask, so the likely shape is to build
the cone at the placement location first, read its margins, and derive
the apex after; or a per-kind door on `geom` that `representability_margins`
and this arm both call.

Found by ATREST-6's sweep for restated convention bounds.

## Fence

EXCH (`crates/step-import`); the `geom` door is `props` ground and read,
not edited.

- 2026-11-02 — moved from INTERP to IMPORTGATE by `git mv` when INTERP merged into IMPORTGATE, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and INTERP had fallen far under it).

## Closed (2026-12-02, PR 8014)

The cone's half-angle is `geom::HalfAngle`, an exact type with one mint
(GERM `[sizes]` stage S4). The `CONICAL_SURFACE` arm
(`Resolver::surface`, `crates/step-import/src/entities.rs`) mints the
file's number through `HalfAngle::given` before it divides by the
tangent, and the `f64` literal is gone; `representability_margins` no
longer states the cone's bound either, so the range is written once, at
the mint. Row: `review_probes::a_cone_whose_semi_angle_is_outside_its_range_refuses_at_its_record`.
