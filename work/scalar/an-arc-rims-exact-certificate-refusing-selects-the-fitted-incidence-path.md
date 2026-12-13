---
id: an-arc-rims-exact-certificate-refusing-selects-the-fitted-incidence-path
kind: issue
title: An arc rim's exact image whose certificate refuses sends the incidence certificate to the fitted image, a certificate verdict choosing the next certificate
status: open
opened: 2026-12-13
priority: P2
cost: E
parent: a-certificates-verdict-selects-what-is-built-at-three-sites
---

Found by the sweep of `a-certificates-verdict-selects-what-is-built-at-three-sites` (2026-12-13), on base `3220734c9`.

`crates/geom-brep/src/edge_nurbs.rs` `exact_arc_rim` certifies an arc rim's exact `IsoArc` image (`PcurveCache::certify`) and folds the verdict into `ExactRim`: `Certified`, `Refused` or `InBand`. Its readers, `plane_nurbs_incidence` and `nurbs_pair_limbs`, take the exact certificate's numbers where it certified and otherwise read the carrier's fitted chart image (`chart_image` from the foot schedule) and its limbs instead, the exact refusal kept only to name it beside the fitted path's refusal (`after_exact`). So a certificate's refusal chooses which image's limbs the edge certificate holds.

This is inside certification, not construction: both paths are sound bounds, and nothing built changes, only which certificate the edge carries and how tight it is. Whether DL5.3's "a certificate's verdict never selects a construction" reaches a certificate choosing its next certificate is the question; the fitted image is a proposal (DL5.2), admitted by its own check. Measured: in `topo`, `sweep` and `geom-brep` (13,240 tests) the exact certificate refused 6 times, all in its own unit rows (`onpair_plane_nurbs` ×2, `spline_pair_arc_rim` ×3, `edge_nurbs::in_band_rim_rows` ×1).
