---
id: a-corner-lands-at-a-foots-parameter-that-may-be-chosen
kind: issue
title: A corner on one pair of surfaces lands at a foot's parameter, which may be chosen and not found
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by reading, in PR 10875's fix pass, while tracing who takes what `Curve3::foot` hands out. No input that reaches it has been built.

Where a point is on a circle's axis every parameter is equally near, so `Curve3::foot` chooses one (`at_a_point`, `crates/geom/src/curves/on_carrier.rs`) and says so: `Foot::nearest` is `None`. `passes_nearest` (`crates/topo/src/offset_derive.rs`) returns `Foot::seed` without asking, and `place_on_pair` (`crates/topo/src/replace_face.rs`) lands a moved vertex at the carrier's point there.

So where the old corner is on the axis of the moved section's circle, the vertex would land at a point that nothing fixes, and at a dual with a tangent that is not the foot's. That needs the section's circle to have moved by its own radius, which an offset reaches only where it collapses the section, so other refusals may come first.

**Done when** `place_on_pair` refuses where the foot is not nearest, or a comment there says what excludes it.

**The gap at a chosen parameter** (2026-12-25, by reading). `Foot::gap` there is
a `T` whose rate is that of the chosen parameter. Its production readers only
decide on it: the pose window, the span and the walk in
`crates/geom-brep/src/curve_pair/`, `nearest`, `continuing_at` and
`passes_nearest`'s callers in `crates/topo/src/offset_derive.rs` and
`replace_face.rs`, and `solid_contain/curved_edges.rs`. None stores it. So it
could answer at `T::Value`, which would hold by type what `at_a_point`'s
comment asks of its callers.
