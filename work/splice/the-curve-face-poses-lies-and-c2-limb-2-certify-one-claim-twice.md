---
id: the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice
kind: issue
title: curve_face::pose's Lies rungs and C2 limb 2 (pcurve_cache::limb2_offset_sup) are two independent instruments for one claim, a carrier lying within the band of an analytic surface
status: parked
opened: 2026-11-29
priority: P1
cost: M
refs: [a-torus-meridian-rims-span-bound-is-wider-than-the-band, a-villarceau-circle-lying-on-a-torus-is-unsettled]
branch: splice/pose-lies-reads-limb2
design: true
blocked_on: [7898]
---


Filed by the TANG orchestrator from the two designers on `a-torus-meridian-rims-span-bound-is-wider-than-the-band` (2026-11-29), who both read the code and agree on this.

## Finding

Two readers answer "every point of this carrier over the span is within the band of this analytic surface", and neither calls the other (nothing under `crates/geom-brep/src/curve_face/` reads `pcurve_cache::limb2_offset_sup` or `analytic_edge_limbs`):

- `geom_brep::curve_face::pose`'s `Pose::Lies` is a set of closed-form rungs per kind pair (the coaxial constant residual; the meridian rung `meridian_deviation`, PR 4343; the plane offset; the constant composite). Where no rung fits it can only rule `Lies` out from sampled residuals (`not_lies`), never answer it, so a Villarceau circle escalates (`work/germ/a-villarceau-circle-lying-on-a-torus-is-unsettled.md`) and an ellipse can never be decided to lie on a surface.
- C2 limb 2 (`crates/geom-brep/README.md`; `pcurve_cache::limb2_offset_sup`) is the general reader: the surface's implicit composed with the carrier, enclosed as one composite, converted to metres per span by a lever. A designer's probe (rings 5 and 1.1, tube 0.06, f64) had it certify a torus meridian against torus, sphere and cylinder, a Villarceau circle against its bitangent plane, and a coaxial control, and rule out a meridian lifted 1e-7.

Two implementations of one logic (P1, `work/README.md` Priority). The designers' coherent end state: the pose's general `Lies` reads limb 2 (or the shared composite), with its closed-form rungs kept only as fast paths where they are better conditioned (the meridian rung in lengths holds on thin rings at ε 1e-12, where limb 2 refuses `KernelLimit`). That would also settle the Villarceau row.
