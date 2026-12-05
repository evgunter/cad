---
id: the-line-straddle-rule-is-written-twice-and-on-plane-restores-the-retired-shape
kind: issue
title: The line-straddle rule is written twice (planar lane and factored read), and the test-only on_plane restores the retired plane wrapper's shape
status: open
opened: 2026-12-01
priority: P3
cost: E
---


## Finding

From the GERM U4c review (PR 7818).

- **The line-straddle rule is written twice.** The planar lane
  (`crates/topo/src/boolean/reduce.rs:1256-1330`) and the factored read
  (`crates/topo/src/boolean/factored_crossing.rs:386-408`) each decide a
  line's crossing of a plane from its record-aware end sides: a crossing
  strictly inside the span exactly where the ends straddle the plane, an
  end on the plane owning a root beside it, and a straddle with no
  crossing failing loud as `ClassificationInvariant`. The two copies can
  drift.
- **`on_plane` restores the retired wrapper's shape.** The test-only
  `geom_brep::curve_face::plane_crossing::tests::on_plane`
  (`crates/geom-brep/src/curve_face/plane_crossing.rs:152`, with its
  `Meet` enum) was added to port main's three plane-door rows onto
  `cross`. It is the retired `ConicPlaneMeet` again, in test code: rows
  written against it read a shape no production reader has.

## What is needed

One function for the straddle rule, which both readers call; and the
three rows (`curve_pair/pose.rs`, `curve_pair/arc_held_rows.rs`) read
`cross`'s answer directly, with `on_plane` retired.
