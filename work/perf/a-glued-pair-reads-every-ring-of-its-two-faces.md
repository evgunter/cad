---
id: a-glued-pair-reads-every-ring-of-its-two-faces
kind: issue
title: the glue door reads every ring of a pair of parallel caps
status: open
opened: 2026-12-25
priority: P2
cost: M
---

The glue door takes only the pairs of faces whose boxes meet, and then
reads each pair over both faces whole. A drill through a plate offers four
pairs of a plate's cap with the drill, and each cap has every other hole as
a ring.

`decided_glue` (`crates/topo/src/boolean/glue.rs`) is 56M instructions of
the 99-hole cut's 1,356M (callgrind, one thread, assertions off, the head
of the unit `an-operations-other-searches-box-every-face-again`), and it
grows with the holes:

- 43M in `verify_distinct` (`crates/topo/src/boolean/mod.rs`): 21M of it
  is `rim_wedge::rims`, the rims of the whole face, and 16M is the box of
  the face's cover and the farthest point of it;
- 12M in `carrier_pair::verdict::read`, by `seated_extent`, the cover's
  ball again.

The cover and its box are held with the operand's boxes
(`BodyBoxes::of_face`, `crates/topo/src/face_boxes.rs`), so those reads
could start there. The rims that matter are the ones whose box meets the
other face, and `RingBoxes` in the same file finds them.

Part of `[operations.local]` in `docs/DESIGN.md`.
