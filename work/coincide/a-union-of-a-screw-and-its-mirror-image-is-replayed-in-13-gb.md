---
id: a-union-of-a-screw-and-its-mirror-image-is-replayed-in-13-gb
kind: issue
title: Asking whether a screw and its mirror image share an axis at the union that joins them takes 13.8 GB in the symbolic replay
status: open
opened: 2026-12-27
priority: P2
cost: M
---

A threaded rod is unioned with a block, the whole is mirrored in the
block's far face, and it is unioned with its image. The coincidence door,
asked at that last union whether a wall of the rod and the same wall of the
image are about one axis, replays the union at `Sym<f64>`
(`crates/editor-core/src/coincide/replay.rs`) and grows to 13.8 GB before
it is out of memory.

The memory goes in the section of a plane against the screw's spline wall
(`crates/geom-brep/src/curve_face/line_patch.rs:965`). It is not the
reading of a screw's walls about its axis output: the same row takes the
same memory with that arm taken out.

The probe is `p9_mirror_reduced` in `crates/editor-core/tests/probe_three.rs`
at commit 3096261418 (branch `newverbs/review-three-tudqcp-probes`), run
with `BLOCK=1`. Its row is written by hand. No document was seen whose own
rows ask it.

Beside `a-row-of-a-union-cut-against-a-spline-wall-is-never-proven`, which
is of the replays that refuse there after a wait. This one has no bound.
