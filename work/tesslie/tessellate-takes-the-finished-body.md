---
id: tessellate-takes-the-finished-body
kind: issue
title: tessellate takes &Body, so its closed-at-rest precondition is prose and its census cannot run in every build
status: open
opened: 2026-12-10
priority: P1
cost: M
refs: [8836, two-coincident-edges-between-one-vertex-pair-mesh-non-manifold]
---


Filed by the TESSLIE orchestrator (2026-12-10) from the two designers' weighing of `two-coincident-edges-between-one-vertex-pair-mesh-non-manifold`; decision (2) of the `[ev]` PR 8836, parked on Ev's answer.

`mesh::tessellate` takes `&Body<f64>`. Its precondition, that the body is closed and at rest and is not re-validated, is a doc sentence, and so is the cross-face census's (`unpaired_chord_segment`'s PRECONDITION paragraph). That is why the census's under-use arm is debug-only: in a release build, an open or Euler-scaffold body would panic there, blaming the mesher for its caller's input. Both designers recommend that `tessellate` take the finished body (`&AtRestBody<f64>`), independently of the tie-chording row. The signature then states the precondition (DESIGN `[unrepresentable]`), the census runs in every build where a failure is a mesher defect, and guards kept only for bodies that bypassed the gate stop being needed (`DomainUnread` on a body with no stored lift).

Owed once Ev rules:
- Change the signature.
- Move each census arm to every build.
- Re-thread the callers: `viewer::scene_of_body`, `fit_delta`, the Python door, pick and combine, and the Euler-built mesh fixtures, which must finish their bodies.
- Unchecked: whether any viewer or Python caller meshes a body that has not passed the gate (a mid-edit preview). Measure that first. If one exists, the census refuses typed on an open body instead.

## Ratified (2026-12-10)

Ev on PR 8836: "i think this is good!" `[mesh.ties]` is in `crates/mesh/README.md`, and this row is open.
