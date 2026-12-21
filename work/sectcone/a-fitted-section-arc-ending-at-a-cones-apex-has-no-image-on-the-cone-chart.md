---
id: a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart
kind: issue
title: A fitted section arc ending at a cone's apex has no image on the cone's chart, so a ball or rod through the apex stops at the finish
status: dispatched
opened: 2026-12-17
priority: P1
cost: M
branch: sectcone/apex-arc-chart
---


Filed by `sectcone/join-apex-node` (the join's apex-node half of `the-join-reads-no-cone-apex-node-that-the-carry-marches`), 2026-12-17. The code is PCERT's ground (`geom_brep::pcurve_cache`); the row is SECTCONE's because it is the next wall of SECTCONE's cone × curved apex poses.

## What

Once the boolean reads a cone's apex on a curved face as the face pair's section node (germs minted from the node's arc ends, the chord naming the node end, the zip reading the apex's one-vertex seam), the poses below reach the finish and stop there. Each finding is a half-edge of the section arc on the cone face, and it reads one of two ways:

- `ResultInvalid { NotFinished [Pcurve { Certify { NoGeneralLane { chart: Cone, carrier: Nurbs, gap: Pose { piece, channel: Azimuth } } } }] }`, the piece reading the axis (`piece: 0` in most runs; one review run read `piece: 150`);
- `Pcurve { Certify { Escalated { check: GeneralLane, cause: pcurve_projected_sector } } }`, the same sector check in band (margins about 1e-9 to 7e-9 at ε 1e-9).

The arc's carrier is the march's fitted NURBS, and it ends at the apex. The projected general lane's sector check (`pcurve_cache/projected.rs` `piece_sector`, `pcurve_projected_sector` on the piece's radial box) reads a piece's box reaching the axis, or in band of it, so the piece has no azimuth branch.

Pinned by `sweep` `a_cone_with_a_ball_or_a_cone_in_every_order.rs` `a_ball_or_a_rod_through_the_cones_apex_reads_its_node_in_every_order`: a ball of radius 0.4 on the apex within one face and across a seam meridian, with `K` in place and moved off every axis, and a rod whose wall runs through the apex, each in ∪ ∩ ∖ and both orders. All 30 runs end on the first reading at ε 1e-9; the row accepts either. The reviews of PR 9560 reached the second on a ball whose centre is mirrored through the apex (6 of 24 runs) and on a second cone whose side holds `K`'s apex (4 of 6 runs; the other 2 on the first).

Not every pose through the apex gets here. A rod through `K` moved off every axis (apex `(0.3, 1.8, 0.5)`, the rod's axis along `(cos −0.5, sin −0.5, 0)` from it) escalates `ruling_branch_cut_straddle` in the section, before any pierce (pinned by `a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order`); the review of PR 9560 tabled the other poses near this one and what each reaches.

## The likely shape

This is the third case of PCERT's `the-pose-gap-cannot-tell-through-the-singular-set-from-beside-it`: a carrier that ends on the singular set, at a vertex of its face. CHARTTAIL imaged that case for a conic on a sphere pole (`projected::PoleEnd`, `chart_pcurve_over_ends`): the producer states the end on the pole, and the image reads the azimuth there off the reduced radial. The cone's apex, under a fitted carrier, has no such reading yet. Its azimuth at the apex is the node ray's. The ray is the section node's (`SectionNode::rays`, a ruling of the cone in the partner's tangent plane), so the producer could state it.

## Done when

The pinned row's runs build, or stop past the finish with a different named refusal. Each built body is valid at tier 3, and the volumes close as `a_cone_with_a_ball_or_a_cone_in_every_order`'s `every_order` closes them. The row is re-pinned at the new outcome, at ε 1e-6, 1e-9 and 1e-12.
