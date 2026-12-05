---
id: two-curve-face-rows-spell-the-bands-k-by-hand
kind: issue
title: Two curve_face test rows still spell the band's K as escalate over zero
status: open
opened: 2026-12-03
priority: P4
cost: E
---


Left by `band-k-is-spelled-escalate-over-zero-at-every-site`, which gave `geom_core::Band` its `k()` and folded every other site, because `crates/geom-brep/src/curve_face/` was a live lane's ground that day.

- `crates/geom-brep/src/curve_face/cull_rows.rs`: `let k = b.escalate() / b.zero();`
- `crates/geom-brep/src/curve_face/end_rule_rows.rs`, `fn k`: `band().escalate() / band().zero()`

Each becomes `Band::k()`, bit for bit. Not these: a scaled quotient such as `1e5 * b.escalate() / b.zero()` (`pcurve_cache/closed_image_rows.rs`, twice), `eps * band().escalate() / band().zero()` (`geom-brep/tests/m5_pr7_ssi.rs`) and `0.95 * band.escalate() / band.zero()` (`topo/src/splitting/spline_arc.rs`) multiplies before it divides, so `x * band.k()` moves its last bit.
