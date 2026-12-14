---
id: a-merges-planar-join-re-reads-a-held-vertex-through-the-chord-it-mints
kind: issue
title: A merge's planar join re-reads a vertex the class held at ε through the chord it mints, and types the in-band reading as the kernel's
status: open
opened: 2026-12-10
priority: P2
cost: E
---


Found by the TOPO band-edge lane (branch `topo/band-edge-cert`, 2026-12-10) tracing the third path of `a-cell-the-class-reading-holds-at-the-band-edge-escalates-its-certificate`. That row's fix makes the class reading read each moved cell with the write gate's own instruments, so the class and `Body::one_record`'s gate now agree. This path is not that disagreement: it is a reading of new geometry minted after the act.

**Reproduced:** the wall fixture of `crates/topo/tests/a_glued_class_is_read_whole.rs` with `half_dome(4, 0.1)` (offsets 0, 0, −0.1, −0.3, −0.6, −1.0 ε; the last sums to exactly `−1.0` in `f64`, so the far end stands exactly ε off the first strip's plane). Through `Body::merge_coplanar_faces`, at ε = 1e-9 and 1e-12 (at 1e-6 it merges):

- The class holds the first strip's record. The far end's vertices read exactly ε, which is Zero (the band is closed), and the within-band reader reads the far edges within, as the gate then does. The act certifies.
- The merge's join then joins the cap edges along the merged wall. Its planar arm, `join_one` in `crates/topo/src/boolean/edge_join.rs`, mints the joined edge as the chord `EdgeCurveSpec::line_between(m.start, m.end)` (`geom::Line::chord`, a unit direction over the chord's length) and describes it with `describe_minted_edges` (`crates/topo/src/boolean/ops.rs`). The chord's far end, evaluated through that carrier, reads the same far vertex against the kept plane as the enclosure `[9.999999999999999e-10, 1.0000000000000003e-9]`, which straddles ε. `of_describe` raises `BooleanError::Escalated { decision: EdgeOnFaces }`.
- The merge door types that refusal through `JoinRefusal::of` (`edge_join.rs`) as `JoinRefusal::Kernel { kind: Escalated }`: "merging coplanar faces: the join of two edges meeting at a vertex on one curve refused (Escalated)". At a build this ends in `KERNEL_LIMIT_RECOURSE`, and elsewhere in the door's defect ending. The Boolean types the same reading as the input's, with `EDGE_ON_FACES_LEVER` (D9 row 1, `crate::merge_faces::edge_on_faces_reading`).

**Two defects:**

1. **A decided standing is re-read through a minted carrier.** The chord runs between two vertices the class held on the kept plane. A chord's distance from a plane is affine along it, so it lies within the larger of its ends' readings. Re-deciding it from the chord's own evaluation adds the carrier's rounding to a vertex at the band's edge.
2. **The merge door types an in-band reading on its faces as the kernel's.** The Boolean's own decision table calls it the input's.

**Ways to fix:** the planar join's chord takes its ends' standing from the vertices it joins (the affine argument above) rather than deciding the chord afresh; or `JoinRefusal::of` carries `EdgeOnFaces` escalations as an in-band reading with the lever, as the Boolean does. The first removes the third reading. The second only re-types it.

**Row:** `half_dome(4, 0.1)` through `merge_coplanar_faces` at all three ε either merges or refuses typed in band with a lever, never `Join { Kernel }`.
