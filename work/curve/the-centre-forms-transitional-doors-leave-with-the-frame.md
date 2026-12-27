---
id: the-centre-forms-transitional-doors-leave-with-the-frame
kind: issue
title: The centre form's transitional doors (principal_anomaly, running_principal_anomaly, harmonic_in_parameter) leave with Conic::frame
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Filed by `conic/anchor` (PR 9159). That PR moved `u_ref` and `v_ref` off
`Conic` and gave the readers that still state a conic about its centre in
its principal frame three transitional doors on `geom::Conic`
(`crates/geom/src/curves/conic.rs`): `principal_anomaly(t)` and
`running_principal_anomaly(t)`, the principal anomaly `θ₀ + t` at a
parameter, and `harmonic_in_parameter(k, (c, s))`, a `k`-th harmonic
written in the principal anomaly restated in the parameter. With
`plane_basis` and `semi_axes` they state the centre form
(`plane_basis + semi_axes + principal_anomaly(0)` gives the centre with
no `frame()` read), so `clippy.toml` lists them with the centre's doors
and the census counts their production reads
(`scripts/gates/conic-centre-reads.counts`).

## What is owed

Each caller reads the conic's position instead (`semi_diameters`,
`Position::height`, `along`), and the three doors are deleted. The
callers as filed, each with its `#[expect]`:

- `topo/src/splitting/section.rs` (`plane_section`'s chart arc);
- `topo/src/ring_path.rs` (`ConicArc::distance_floor`'s span);
- `geom-brep/src/implicit.rs` (the torus harmonics and the torus jet);
- `geom-brep/src/pcurve_cache.rs` (`derive_class_zero`'s slant);
- `geom-brep/src/pcurve.rs` (`ellipse_pcurve_on_plane`);
- `geom-brep/src/props/curved.rs` (`require_cone_ellipse`).

Done when no production site reads them and they are gone from
`Conic` and `clippy.toml`.
