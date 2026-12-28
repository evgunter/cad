---
id: the-reach-doors-read-the-session-box-until-the-rounding-reach-is-handed-down
kind: issue
title: The reach doors read the session box until the rounding reach is handed down
status: open
opened: 2026-12-13
priority: P2
cost: E
---

The within-band reader reads a surface's stored frame only within a reach
of the span (`crates/geom-brep/src/curve_face/pose.rs:628`,
`within_reach`). The reach is `STORED_FRAME_REACH`
(`crates/geom-brep/src/curve_face/pose.rs:615`), which is the session box
(`geom_core::tolerance::SESSION_BOX_EXTENT`, 1e3), not the run's own
rounding reach. Every admitted run's reach covers the box. At the least
admissible ε the two are equal, so a lever between the box and the run's
reach is past the reach the door may lean on; at larger ε it is refused
by the stand-in only.

**The lever.** The span's middle point's largest coordinate distance from
the surface's stored point, plus half the span's arc length
(`edge_arc_sup`), decided against the reach by
`k_stats::prove("curve_face_stored_frame_reach", …)`. Past it the reader
refuses `PoseRefusal::KernelLimit(AnalyticRung3Refusal::PastReach)`.

**The moved verdict.** The wall's own circle on a wall stored `1 km` down
its axis (`crates/topo/src/boolean/slit.rs:5412`,
`a_far_walls_own_rim_reads_on_inside_the_box_and_is_refused_past_it`;
lever `far + 0.3 + π/2 ≈ 1001.9 m` at the default ε) read `Lies` on the
base through the run's rounding reach. Under the door it is refused
`PastReach` at the default ε and at ε 1e-6, and `slit` leaves it unread.
At ε 1e-12 (`far ≈ 31.6 m`) it still reads `Lies`. Its in-box twin
(`crates/topo/src/boolean/slit.rs:5423`) pins the edge from the inside.

**Owed.** Once ONEROUND hands the run's rounding reach down from a `Tol`
(`work/oneround/a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol.md`),
`within_reach` reads that reach in place of the box, and the row above
reads `Lies` again at the default ε. `conic/far-touch`'s door beside its
lever table joins this row when it merges.

## Opened, 2026-12-26 (ONEROUND lane)

The trigger has fired: the conic walk unit (PR 9591) threaded the run's
`Tol` through the curve-face doors, and the row this waited on closed
without needing the reach. The rounding reach can be read from that `Tol`
(`geom_core::tolerance::rounding_reach`).

## Narrowed, 2026-12-26 (TALLY, `tally/planar-flush-union`)

The least admissible ε puts the run's reach at the box's *diagonal*
(`geom_core::tolerance::rounding_reach`), not at the box, so the paragraph
above that calls the two equal is wrong. `STORED_FRAME_REACH` is now the
diagonal (3,464 m), and the lever is the farthest the span's cover stands from
the surface's stored point (`crate::extent::cover_far`). So two bodies in the
box are read against each other at any size, and the wall stored 1 km down its
axis reads `Lies` again at the default ε. What is left here is a lever past the
diagonal: a surface stored farther off, which a larger ε admits, and an ellipse
or a spiric whose cover stands past the diagonal while its points do not (a
cover overstates them by up to 1.4 times).

The two `slit.rs` rows cited above are one now,
`a_far_walls_own_rim_reads_on_inside_the_reach_and_is_refused_past_it`, which
pins the reach from both sides. Once the run's reach is handed down, its bound
moves with it.
