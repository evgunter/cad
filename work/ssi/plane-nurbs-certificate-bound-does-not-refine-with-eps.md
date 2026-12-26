---
id: plane-nurbs-certificate-bound-does-not-refine-with-eps
kind: issue
title: The edge lanes re-prove limbs 1 and 2 on a spline chart instead of reading them off the pcurve row's certificate
status: dispatched
opened: 2026-09-15
priority: P1
cost: H
branch: ssi/edge-reads-its-row
---

Trimmed 2026-12-24 to what Ev decided on PR 8918 (2026-12-11). The row was filed because limb 2's bound came from an image on a fixed sample schedule and did not refine with epsilon. PR 7537 deleted that image: a carrier's image on a spline wall is now one function, `geom_brep::carrier_image`, which refines to its share of the band. The older measurements are of the deleted image and are in git (`git log --follow`).

## Decided (Ev, PR 8918, 2026-12-11)

- **One proof.** On a spline chart, the edge certificate's limbs 1 and 2 are the pcurve row's certificate, read off the row that the one image function returns. The edge does not prove them again. The text is `crates/geom-brep/README.md` C2.
- **A cap reached is its own typed failure**: not a refusal of the edge, not "not yet", and never a panic. Its kernel-wide form is SCALAR's `a-reached-cap-has-no-typed-refusal-of-its-own`.

## What remains

- The edge lanes read limbs 1 and 2 off the row. Today `residual_nurbs_limbs` (`crates/geom-brep/src/edge_nurbs.rs`) calls `chart_image` and then `ssi::certify::certify_branch` for every limb.
- The image's cap is typed as a cap reached, on SCALAR's type if it has landed, or in an arm of its own until then.
- `INTERIOR_COLUMN_SCALE = 1/1024` in `crates/sweep/tests/m8_4_intersection_iso.rs`, a fixture shrunk to fit the old bound, and that file's epsilon stand-downs are re-read against the new image.

Nothing blocks it: PR 7537 is on main.
