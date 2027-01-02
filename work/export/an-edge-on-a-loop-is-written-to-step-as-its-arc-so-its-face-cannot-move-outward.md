---
id: an-edge-on-a-loop-is-written-to-step-as-its-arc-so-its-face-cannot-move-outward
kind: issue
title: An edge on a loop is written to STEP as its own arc, so a joint read back cannot have its flat moved outward
status: open
opened: 2026-12-28
priority: P2
refs: [reanchor-does-not-extend-a-spline-carrier-the-wall-would-carry]
---

Found by PR 12060, which lets the flat cut across a joint of two rods move
outward. Write that body to STEP and read it back, and the outward push
refuses `ReanchorPastCarrierEnd`, its gap the whole move. Moved inward, the
body read back is right by volume.

An edge on a closed spline stores the whole loop (`Curve3::Periodic`), and the
writer states `EdgeCurve::carrier()`, the clamped stretch over the edge
(`crates/step-export/src/writer.rs`, the `Curve3::Periodic` arm of the edge's
curve). So two arcs of one loop are two curves in the file, neither goes on
past its edge, and the importer has no loop to state them on.
`crates/step-import/tests/a_rod_joint_read_back_moves_its_flat.rs` pins the
refusal.

**To do:** write the loop once, as a closed `B_SPLINE_CURVE_WITH_KNOTS`, with
each arc an `EDGE_CURVE` on it between its two vertices, as an arc of a circle
is written; and have the importer state a closed uniform-knotted spline as a
loop. What other kernels make of an edge across the closed spline's seam is
not looked into. The other route is the offset's own, extending a curve that
ends at the moved face
(`work/shell/reanchor-does-not-extend-a-spline-carrier-the-wall-would-carry.md`).
