---
id: a-shared-rows-incidence-refusal-does-not-name-its-wall
kind: issue
title: A shared row refused for its carrier's incidence does not say which of its two walls refused
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found by the review of PR 11579.

A shared row is certified on each of its two walls (`crates/geom-brep/src/certify.rs`, `row_certificate`). A refusal of a wall's image names the wall: `CertifyError::Row` carries its `SurfaceKey`. A refusal of the carrier's incidence on that wall is `CertifyError::Incidence`, whose `IncidenceRefusal` carries no key, so the message does not say which wall the edge is off or in band of. The refusal of a spline lane by an incidence read (`spline_lane_refusal`) has the same gap: either surface of the pair may be the one.

The ending is right in every case. What is lost is which face to look at.

## What closing it needs

A surface key on the edge certificate's incidence refusal. `IncidenceRefusal` is shared with the pcurve doors, whose reader already knows the surface, so the key belongs on `CertifyError::Incidence` and not in the payload. Its readers are `topo`'s `validate.rs` (`classify_certify` and the reasons) and the samples in `test_support_samples.rs`, and `mint_refusal`, which reads one surface, would name it.
