---
id: a-line-wedge-weighs-a-curved-sheet-at-the-edges-length
kind: issue
title: A line's wedge weighs a curved face, and both faces of a curved edge, at the edge's length and not at how far they run
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`crates/topo/src/census.rs` `sheet_reach` weighs a planar sheet beside a
straight edge at the face's own run, and every other sheet at the edge's
length: a cylinder's or a cone's face beside its ruling, a spline face beside a
straight edge, and both faces of a curved edge (`curved_overlap_sides`).

The Boolean's result gate asks the same of two edges on one curve
(`census::curved_wedges`, on main since 2026-12-30): `curved_edge_at` hands the
wedge an edge that is not straight, so both its sheets are weighed at the
edge's length there too.

So a long ruling beside a narrow curved face can still decide a lean whose
material is in band, and a short one between wide faces can leave a decided
overlap in band.

Why the planar measure does not serve: a curved face's sheet is its tangent,
which the face leaves as it bends, so how far the face reaches in that
direction can be zero (a half turn of a cylinder) while the face is wide. A
sheet beside a curved edge turns along the edge, so it has no one direction to
be measured in. `census::wall_beside` measures a curved wall against a curved
face by its bend, and may be the reading to use.
