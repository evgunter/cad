---
id: boolean-reads-face-pair-facing-at-a-point-four-more-ways
kind: issue
title: Four readers of two faces' facing at a point decide their own cosine sign beside a reading that already decided the pair
status: open
opened: 2026-11-12
priority: P2
---


Found by the face-pair unit's sweep (`face-pair-contact-pairing-has-four-spellings`). That unit moved the census, the link, `at_rest` and the contact row onto the reading each one's question is about. Four more readers in `crates/topo/src/boolean/` ask whether two faces' outward normals point one way or opposite ways at a point. Each decides its own cosine sign under its own K name and lever:

- `overlap.rs` `one_sense` (`bool_overlap_senses`): two faces on one carrier, read at the middle of the first face's first edge over an unsourced unit lever. Whether two faces on one carrier face one way is what the carrier relation (`carrier_pair_relation`: `SameOriented` / `SameOpposite`) decides once per pair.
- `join.rs` `stands_on` (`bool_rim_face_opposed`): a rim face's plane normal against the other operand's plane normal `n_f`, levered by `wedge_reach`. Deleted on 2026-12-07 by SPLICE (`splice/sense-free-coplanar-overlap`): the join takes a closed rim at a planar face's boundary vertex whatever the two faces' facing.
- `node.rs` `wall_sense` (`bool_node_wall_sense`): a tangent wall's outward normal against its partner's, after tangency was read. It is a material pairing of a tangency, which is `geom_brep::Tangency::pairing`'s question, or `GradientAlignment::turned` where no token is held.
- `sectors.rs` `tangent_lump`, its exact-zero osculating residue (`tangent_lump_senses`): a tangent sector's outward normal against a reference normal, read to pick the `PlaneRelation`.

Wanted: for each, find the reading that already decided the pair parallel or one carrier, and read the facing off it, as the face-pair unit did. Where none exists, read through `geom_brep::gradient_alignment`, which returns `Perpendicular` only past a lever decided positive. Not executed; the four were found by reading.

Found by the fix pass's wider sweep, outside the boolean (same question, its own spelling):

- `topo/src/shell.rs` (the walls-facing scan before `moved_walls_cross`): `shell_walls_antiparallel_cosine` decides `−(n_a·n_b) − 1` zero, a cosine against the length band with no lever, beside `shell_walls_antiparallel`, which levers the chord `|n_a + n_b|` by the pair's extent. Whether two parallel planes face each other is the face-pair door's question (`geom_brep::carrier_pose`'s `PlanePair::facing`, its parallelism `directions_parallel`), there decided over the faces' arm.

- 2026-12-24 (tracker clean-up): four sites remain, `stands_on` being
  deleted: `overlap.rs` `one_sense`, `node.rs` `wall_sense`, `sectors.rs`
  (`SectorPairRead::LumpSenses`), and `shell.rs`
  (`ShellRead::WallsAntiparallelCosine`).

## Read 2026-12-26 (nothing run)

Two details of the list have changed. `overlap.rs` `one_sense` no longer
uses a unit lever: it levers the cosine by face `a`'s boundary reach from
the point (`crate::cover::boundary_reach_below`), under
`OverlapRead::Senses`. `node.rs` `wall_sense` is now documented as serving
two questions: a node's common normal, and a pierce of a cylinder wall
against the wall's radial (rod or bore). The second compares a face with
its own radial, not with another face, so a facing read off a pair's
tangency could replace only the first.
