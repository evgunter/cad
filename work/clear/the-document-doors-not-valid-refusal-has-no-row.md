---
id: the-document-doors-not-valid-refusal-has-no-row
kind: issue
title: the document clearance door's NotValid refusal has no row: no document body was found that tier 3's battery refuses and whose node still builds
status: open
opened: 2026-11-30
priority: P3
cost: E
---


## What is so

The strict question over one body (`editor_core::clearance`, the
`strict_same` path) runs tier 3's local battery over the leaf's body
(`topo::ClearanceLaneOf::battery`) and refuses
`ClearanceRefusal::NotValid { findings }` where the battery refuses it.
No row reaches that arm. The mutant "the battery's refusal is dropped"
would survive `editor-core`'s clearance rows.

A document reaches the arm only with a body whose node builds and which
tier 3 then refuses. At `f64` a leaf is finished where it is built, so
such a body is `NodeDidNotBuild` before the door; at a box scalar a
leaf is tier 2 alone and could arrive bare. Tried by the last pass of
PR 7666 (`embed/verdict-read`), through `self_intersection` at the
witness tolerance over a `±ε/64` box, each a probe in
`crates/editor-core/tests/m10_5_clearance_interval.rs` since removed:

- a unit block mirrored across its own `−x` face (`Node::Mirror`):
  `Holds`;
- the triangle `(0,0) (1,0) (0,1)` revolved about the axis its edge
  lies on by `1`, `1e-3`, `1e-6`, then seventeen angles from `8e-7`
  down to `1.05e-8`: `Holds` down to `3e-8`; at `2e-8` and `1.5e-8`
  the battery passes and the question runs out of depth
  (`Budget { Depth 40 }`); from `1.3e-8` down the revolve's node does
  not build. No angle is refused by tier 3 with its node built;
- the placed hexagon over boxes from `ε/64` to `10⁶ ε` wide: `Holds`.

## What it needs

One row asking the door of a body tier 3 refuses, pinning `NotValid`
and its first finding. Candidates not tried: a blend's result mirrored
(the suite's uneven plate mirrored across `x = 0` is refused
`EdgeCertification`, at `f64`, through `topo` directly), or a
test-support seat that hands the door a hand-built body.
