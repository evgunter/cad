---
id: a-shared-rims-identity-is-three-epsilon-rows-of-one-displacement
kind: issue
title: rim_wedge::same_circle decides a shared rim's identity as three separate ε rows (radius, centre, levered axis tilt), so a point of one rim can stand ~3ε off the other with every row Zero
status: open
opened: 2026-10-10
priority: P2
cost: M
---


## What

`crates/topo/src/rim_wedge.rs::same_circle` matches two faces'
boundary circles by deciding `rim_circle_radius`, `rim_circle_center`
and `rim_circle_axis_parallel` (tilt levered at the diameter) each
within ε on its own. The three terms displace one circle in the same
directions: a point of B's rim stands off A's by up to |Δr| + |Δc| +
tilt·R. So a rim can match with each row Zero while its points sit about
3ε apart. That is the shape `decide_across` (one `datum ± swing` reading)
exists for, as C4's `Rest` already uses it.

The match feeds `shared_rim`, which hands face A's boundary circle to
`tangent_locus_relation` as the carrier of a seam across the rim, on
the declared door and the glue door (`glue.rs`) alike.

## Where it was found

Both designers on CONTACTHOLD's tangent-tolerance fork (2026-10-10)
found it independently, by reading. It is the one genuine "terms of one
reading decided apart" on the tangency paths. Unmeasured: build two rims
offset by ε/2 in each term and check the match reads Zero while a rim
point stands >ε off.

Filed on HONE (owner of `rim_wedge.rs` with CLEAVE) by CONTACTHOLD.
(CONTACTHOLD orchestrator)

**One displacement margin exists.** `geom_brep::curve_pair::pose`'s
one-curve reading (`one_curve`, row `curve_pair_pose_one_curve`) reads
`one_curve_gap`, which bounds the Hausdorff distance between two conics,
tilt included: `|c_e − c_f| + ‖L_e − L_f·Q‖`, with
`L = Conic::semi_axis_vectors()` and `Q` the way-up flip and Procrustes
rotation (PR 5058, moved into geom-brep with stage (c) of
`the-curve-pair-reader` (closed, PRs 5154, 5162 and 5227)). It decides one curve for every
conic pair in one plane, circles included. `same_circle` is a second
spelling of that question and can read the same reading.

## Merged from `rim-identity-decides-centre-radius-and-axis-one-at-a-time` (2026-12-24, tracker clean-up)

`same_circle` is mirrored by the test helper `rim_identity` in the same file, which moves with it. The other shape a fix could take is one margin carrying both terms, as `decide_across` (`crates/geom-brep/src/intersect.rs`) and `carrier_cyl_reach` (`crates/topo/src/boolean/carrier_eq.rs`) do.

## Read 2026-12-26 (nothing run)

- Still so: `rim_wedge.rs` `same_circle` hands `read_identity` the radius, centre and levered-tilt margins as three separate data, and answers `Zero` with no reading of their sum.
- The reading suggested above cannot be called from there today: `one_curve` and `one_curve_gap` (`geom-brep/src/curve_pair/pose.rs`) are both `pub(super)`, and take `&dyn Conic`, where `same_circle` holds two `Rim`s.
- `one_curve` answers a plain `bool`, while `same_circle` returns the joint `MarginDiag` that `shared_rim` keeps, so a caller needs the margin out as well.
- A nearer precedent is in `geom-brep/src/carrier_eq.rs`: its face-pair door reads the data's sum after every datum reads Zero, and names the case where the sum is past the band (`geom_core::ladder::data_beneath_sum`).
- Next step: choose between exporting the conic gap with its margin and adding a sum after the three rows as `carrier_eq` does.
