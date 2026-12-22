---
id: the-mesh-certificate-reads-about-the-triangles-corner-and-charges-nothing
kind: unit
title: The mesh certificate and validate's normals read about the triangle's own corner and charge no rounding
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/mesh-cert
refs: [8299]
closed: 2026-12-15
pr: 9026
---


## The unit

U12 of the re-posing census (`analysis/oneround/reposing-census/units.md`
and `sites.tsv` on `oneround/reposing-census` at `a2addf0122`), under
Ev's answer on PR 8299. `mesh::cert::{rounding_allowance, verdict}`,
`mesh::validate::{normal_rounding, resolved_normal, normal_bound,
folded}`, and `mesh::join`'s stray-vertex test. The certificate's
deviation is read about the triangle's own corner, and the normal's
cross product from edge differences (which round at `|b − a|`, not at
`|corner|`); `Verdict::Unresolved` and
`TessellateError::RoundingUnresolved` retire. A far body at a fine δ
may read `Exceeded` and be refined where it refused: a cost, not a
refusal.

## Tier

M. A single FULL review on Fable 5.2: a public error variant retires
and the certificate is what tessellation's soundness rests on.

## Closed

Merged as PR 9026 on 2026-12-15. The row was left open on the tracker by an oversight and closed on 2026-12-18 (found by the definite-sign re-scoping).
