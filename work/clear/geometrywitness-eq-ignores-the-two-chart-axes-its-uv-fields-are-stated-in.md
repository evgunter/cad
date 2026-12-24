---
id: geometrywitness-eq-ignores-the-two-chart-axes-its-uv-fields-are-stated-in
kind: issue
title: GeometryWitness's hand-written PartialEq reads its fields without a destructure, so a new field would fall outside equality silently
status: open
opened: 2026-09-15
priority: P4
cost: C
---

`impl PartialEq for GeometryWitness` (`crates/editor-core/src/clearance.rs`)
is written by hand and reads its seven fields by name, with no
destructure. All seven are compared today: the two `chart_axis` fields
this row was filed about are gone, and the parameters are now stated in
the face's stored chart. What is left is that an eighth field would land
outside equality with nothing turning red.

Destructure both sides, as `BuriedWitness`'s `eq` in the same file does,
and take the type's entry out of `KNOWN_HAND_LISTED`
(`crates/test-utils/tests/hand_written_impl_census.rs`). That entry cites
this row at `work/shell/`, where it no longer is.
