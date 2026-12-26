---
id: plane-nurbs-certificate-bound-does-not-refine-with-eps
kind: issue
title: The edge lanes re-prove limbs 1 and 2 on a spline chart instead of reading them off the pcurve row's certificate
status: closed
opened: 2026-09-15
closed: 2026-12-26
priority: P1
cost: H
branch: ssi/edge-reads-its-row
pr: 11588
---

Trimmed 2026-12-24 to what Ev decided on PR 8918 (2026-12-11). The row was filed because limb 2's bound came from an image on a fixed sample schedule and did not refine with epsilon. PR 7537 deleted that image: a carrier's image on a spline wall is now one function, `geom_brep::carrier_image`, which refines to its share of the band. The older measurements are of the deleted image and are in git (`git log --follow`).

## Decided (Ev, PR 8918, 2026-12-11)

- **One proof.** On a spline chart, the edge certificate's limbs 1 and 2 are the pcurve row's certificate, read off the row that the one image function returns. The edge does not prove them again. The text is `crates/geom-brep/README.md` C2.
- **A cap reached is its own typed failure**: not a refusal of the edge, not "not yet", and never a panic. Its kernel-wide form is SCALAR's `a-reached-cap-has-no-typed-refusal-of-its-own`.

## Done (2026-12-26)

- **One reading.** `ssi::certify::ImageOnChart` is the row's check 4 and an
  edge's limbs 1 and 2 on a spline chart, for the edge lanes, a search's
  certificate and the proof run again at rest. Its bound holds at limb 1's
  samples, so limb 1 is read there only to name a refusal.
- **The image's cap** was typed before this unit, by SCALAR's unit 4:
  `WallImageStop::Spent`, with the token of the cap, which ends as the kernel's
  limit at every door. It is not `Refusal::Capped`, since no factor reaches
  `IMAGE_ROUNDS` or `IMAGE_KNOTS`.
- **`crates/sweep/tests/m8_4_intersection_iso.rs`** has no scale and no
  stand-down: its seam attaches at 1 m at every admitted ε.
- **Left:** the mint still runs the same proof again for the half-edge:
  `a-half-edges-row-proves-again-what-its-edge-proved`.
