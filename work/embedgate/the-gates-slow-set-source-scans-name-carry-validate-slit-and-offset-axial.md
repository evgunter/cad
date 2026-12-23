---
id: the-gates-slow-set-source-scans-name-carry-validate-slit-and-offset-axial
kind: issue
title: "Gate red (slow set): three topo source scans name the gate's carry.rs, validate.rs and slit.rs, and offset_axial.rs again"
status: open
opened: 2026-12-15
priority: P2
cost: E
refs: [main-red-the-edge-curve-view-census-finds-census-and-tied-vertex-reading-the-arena-raw, main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps, main-red-two-topo-source-gates-name-files-again-after-their-rows-closed]
---


## Found

PR 9426's hosted "slow set" job was red on four `topo` tests. None of
the files they name is in that PR's diff. All four are red the same way
on the gate itself, `embedgate/gate` `9cc11090d2`. That was measured with
the gate's `crates/topo` checked out in place, in CI's closure config
(`CARGO_PROFILE_{DEV,TEST}_OPT_LEVEL=1`,
`RUSTC_WORKSPACE_WRAPPER=scripts/rustc-test-crates-opt0.sh`,
`cargo nextest run --profile ci -p topo --lib --ignore-default-filter`).
The run was 4 tests, 0 passed. These are slow-set rows, so a lint-time
run never reads them.

## What each names

1. `live::tests::the_public_surface_door_is_read_only_outside_the_crate`
   (`crates/topo/src/live.rs:2303`) names `carry.rs` and `validate.rs`.
   The reads are `Body::face_surface(` in `crates/topo/src/carry.rs`
   (`same_face` and `bucket`), and at `crates/topo/src/validate.rs:12960`. None of the
   three is on main (`git grep` on `origin/main`): they are the gate's
   own.
2. `live::tests::production_reads_an_edges_curve_only_through_the_view`
   (`crates/topo/src/live.rs:2526`) named three raw `get_curve_geom(`
   reads:
   - `crates/topo/src/boolean/slit.rs:3438` (`disc_loop`). This read is
     not on main.
   - `carry.rs` was the third: its `curve` read the arena raw. It is gone
     (2026-12-22, `embedgate/carry-one-source`): `carry::stored_of` reads the
     curve through the edge's view, and the row no longer names `carry.rs`.
   - `crates/topo/src/census.rs:6841` (`curved_edge_at`). This one is
     on main too, at `:6854`, and
     `work/green/main-red-the-edge-curve-view-census-finds-census-and-tied-vertex-reading-the-arena-raw.md`
     (open) holds it.
3. `face_normal::tests::no_source_file_folds_the_bit_by_hand`
   (`crates/topo/src/face_normal.rs:1513`) names
   `crates/topo/src/offset_axial.rs` (`T::one()`, 1), the fold at
   `:1061-1063`. On main the same code is at `:1062-1064`, and the two
   files differ only by five `cover-reader` comments.
   `work/pickup/main-red-two-topo-source-gates-name-files-again-after-their-rows-closed.md`
   closed on PR 9305, which is in both main and the gate. So this one
   is probably red on main too. Main was not run.

The fourth red, `euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it`
(a `TiedVertexUnread` on `VertexKey(2v1)` where `1v1` is pinned), is
held by
`work/green/main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps.md`
(open) and is not this row's.

## Done when

- The gate-only reads (item 1's, and item 2's `slit.rs`) go
  through `FaceView` and `EdgeView`, or are listed as readers that report
  their own miss, each with its reason.
- `offset_axial.rs`'s fold is read on main. If it is red there too, it
  reopens the pickup row or gets one of its own.
- The three scans are green on the gate.
