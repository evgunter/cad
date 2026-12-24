---
id: main-red-a-cone-cap-at-its-crossing-is-refused-at-the-least-eps
kind: issue
title: main refuses its own cone cap at the least eps: the cap whose rim ends at the crossings does not certify its description at 1.37e-12
status: open
opened: 2026-12-24
priority: P1
cost: M
---
At ε 1.37e-12, the least that main admits (`.config/least-eps`),
`a_cone_cap_whose_rim_overruns_its_crossing_is_refused::a_cap_is_described_on_the_cone_only_where_its_rim_ends_at_the_crossings`
(`crates/sweep/tests/`) fails on main at `284336fd949`. The honest pose, a
rim split at the crossings themselves (0 ε off), is refused:
`DescriptionUncertified`, limb `SurfaceResidual`, sample 4, margin
−1.902727975178209e-12 against a zero band of 1.37e-12
(`geom_brep::CertifyRead::OnSurface1`). It passes at 1e-9 and 1e-6.

The row's own spline is meant to stay within a tenth of ε of the ellipse:
its step is `(30ε)^¼`, and a cubic Hermite span of length `h` misses by
`h⁴/384`. Not looked into: whether the residual is the spline's, the
cone's, or rounding in the reading.

**What would close it:** the 0 ε pose is described and finishes at every ε
that main admits, or the row says why the least one cannot take it.
