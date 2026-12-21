---
id: main-red-the-band-pose-at-the-tubes-top-escalates-the-tangent-touch-moot-at-1e-6
kind: issue
title: At ε = 1e-6 a plane one band zero under the donut's tube top escalates contact_tangent_touch Moot instead of refusing TangencyUnsupported
status: open
opened: 2026-12-15
priority: P2
cost: M
---


## Finding (2026-12-15, EMBEDCHART lane `embedchart/band-extent`)

`crates/sweep/tests/germ_plane_torus_frame.rs`'s
`a_band_pose_under_the_tubes_top_reaches_the_donuts_door` is red at
`CAD_TOLERANCE_EPS=1e-6` on main `6750cd3dee` (dev opt-level 1). It fails
at its `delta == zero` arm (the assert near `germ_plane_torus_frame.rs:758`),
which wants the pair refused typed `TangencyUnsupported` at the band's
edge:

```
δ = 0.000001, the donut, T ∪ P: refused at the band's edge, got
Err("the op: Err(Escalated { decision: Coincidence(Contact, Moot),
diag: Indeterminate { margin: MarginDiag(Enclosure {
lo: -1.0000002944627173e-6, hi: -9.99231395500321e-7, .. }),
terminal_sliver: false, band: Band { zero: 1e-6, escalate: 9.999999999999999e-6 },
predicate: Some("contact_tangent_touch") } })")
```

The touch's margin (`contact_tangent_touch`,
`crates/topo/src/boolean/contact_verify.rs`) is enclosed across the
band's zero, `[−1.0000003e-6, −0.99923e-6]` against `1e-6`, so the
contact decision escalates `Moot` before the glue door's typed refusal
is reached. That is the boolean's decision, not the certificate's: it is
red identically with `face_extent`'s new periodic bound switched off
(`TMP_NOF1` on `embedchart/band-extent-measure`).

Not traced: whether the row's band-edge reading or the touch's
enclosure is what should move. `contact_verify.rs` is claimed by many
programs (`work.py territory`), so this is filed here to be routed.

**Reproducer:** `CAD_TOLERANCE_EPS=1e-6 <sweep all> --exact germ_plane_torus_frame::a_band_pose_under_the_tubes_top_reaches_the_donuts_door`
(about 11 s, dev opt-level 1).
