---
id: crossings-at-one-point-take-one-key-three-ways-with-no-shared-home
kind: issue
title: Crossings at one point share one key three ways, keyed three ways, with no shared home
status: closed
opened: 2026-11-22
priority: P1
cost: M
closed: 2026-12-07
---

Found by the review of PR 7421 (`heldrecords/split-keys`). The fact is
`crates/topo/README.md` tier 3′: "vertices an op knows or decides to be one
point share one point key". Three doors state it, each keyed its own way,
and no function or page is home to it.

## What

- **The Boolean's output stage.** `boolean/zip.rs` `share_points` keys by
  class: the seam correspondence's classes (`point_classes`) and the
  result's vertex-vertex record classes (`boolean::ops::record_classes`).
  It moves each class onto the first-written side's smallest key
  (`ops::PointOwners`). A mint that lands on another vertex's bits gets
  into a class only by its `VertexVertex` record. That is how
  `boolean/reduce.rs` `split_logged` works: its `at` is `Some(p)` from the
  `FaceContainment::OnVertex` pierce and from `split_other_at_point`, it
  mints a fresh key, and `push_vv` records the pair.
- **The Boolean's slit lane.** `boolean/slit.rs` (the crossing walk over
  `crossed_edges`, then `ordered`) calls `split_edge_onto` with
  `ordered[k].point` on the crossed loop edge and again on the slit edge.
  Each call mints its own key on the same bits, and the two vertices are
  `joined`. **Unchecked:** whether those copies, and the slit lane's
  `mev_null` copies, reach `share_points` through a record, or stay on two
  keys at one point.
- **The split.** `splitting/classify.rs` `insert_crossings` (PR 7421) keys
  by structure: two line edges on one pair of end point keys. It lands the
  later crossing with `split_edge_onto` on the earlier crossing's point,
  then calls `Body::share_point` onto its key, and writes no record.

`Body::share_point`'s doc now names both callers and the premise each
holds.

## Direction

Give the fact one home: a mint that lands on a point the op already holds
lands on its key (`split_edge_onto` taking a `PointKey`, say). Then each
door's own question is only which point it knows is the same, by
structure, by a record, or by a decided Zero. `split_logged`'s and
`slit.rs`'s callers would stop minting a key they later fuse away.

## 2026-12-07 — the Unchecked point, answered by a hosted probe

Neither. On main `8eb91f270` the slit lane's copies never reach
`share_points`, which runs before `part_riders`, and none stays on a
second key. A scratch build (`heldrecords/crossings-one-key-measure-probe`)
counted, as each `part_riders` returned, the vertex point keys holding
bitwise-equal points, and panicked wherever a division or
`rest_on_boundary` ran. Hosted probe run 47886903974, over topo, sweep and
editor-core with the slow set, reached ten rows. Two are in `topo::all`,
`three_solids_on_one_line` ×2. Eight are in `sweep::all`:
`review_4831_probes::p12_…`,
`edges_lying_in_a_face_part_wherever_they_lie` ×3,
`an_edge_running_past_a_face_reads_its_crossings::a_crossing_at_a_shallow_angle…`,
`a_pierce_held_in_a_curved_face::a_cylinder_wall_holding_the_pierce…`,
`a_cone_apex_on_a_plane_through_it::a_wedge_cut_along_two_rulings…` and
`a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face`.
Between them they ran one or two division crossings, one
`rest_on_boundary` and one `mev_null` copy. Every one returned with no two
keys on one point, and every copy sat on its original's key.

The two vertices `divide` minted at a crossing are joined by the parting
(`fuse_by_joint`, whose `kev` frees the dead vertex's key), and
`part_riders` refuses `Unjoined` on any crossing it leaves unjoined. The
`mev_null` copies share their original's key by construction. So this was
not a tier 3′ defect. It was a second key that was minted and then fused
away. That mint is retired by `split_edge_onto` taking the vertex the split
lands on (PR 8734).

## 2026-12-08 — the landings' pins

The review's mutant M2 sends all three callers back to bits-mints, and
each caller has a row that goes red under it. The split's is
`a_keel_wrapped_at_both_ends_splits_as_a_ring::a_later_cut_across_the_ring_builds_and_so_does_one_through_its_tip`,
read through the split's result. The slit's two are read at the door,
because after `part_riders` the two vertices are one:
`boolean::slit::spline_rider::a_division_lands_each_crossing_on_the_key_it_joins`
and `…::an_end_resting_on_a_boundary_edge_divides_it_on_its_key`.
