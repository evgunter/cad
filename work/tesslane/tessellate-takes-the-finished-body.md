---
id: tessellate-takes-the-finished-body
kind: issue
title: tessellate takes &Body, so its closed-at-rest precondition is prose and its census cannot run in every build
status: closed
opened: 2026-12-10
priority: P1
cost: M
refs: [8836, two-coincident-edges-between-one-vertex-pair-mesh-non-manifold]
pr: 9054
closed: 2026-12-13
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

## Closed (2026-12-13, PR 9054)

- `mesh::tessellate` and `tessellate_with` take `&AtRestBody<f64>`.
- The cross-face census's `short_of_two` arm runs in every build, with its typed `TieChainsApart` branch. This ends NOTE-1 of PR 9046.
- The caller census found no mid-edit preview. Every production caller already held a finished body. The tour's `run_body` finishes once with the scene's records, and a tier-3′ refusal on an at-rest scene is narrated.
- Four mesher guards are now `unreachable!` behind the finish gate (`UnsupportedSurface`, `NullScaffoldEdge`, `EmptyLoop`/`OuterEmpty`/`RingEmpty`, `DomainUnread{Gap}`), and three error variants are removed.
- 89 gate-refused mesh tests are deleted. Their dispositions are in `mesher-refusals-whose-only-witnesses-the-gate-refuses` (P3) and `mesh-coverage-lost-with-the-gate-refused-fixtures` (P2).
- Restored as finished-body rows, so live refusals and the Gap retirement are still witnessed: `a_seamless_band_refuses_its_outer_loop` and the two stripped-row rows.
- The self-slit plate is refused at the finish (`RingMeetsRing`), so the census's `unreachable!` wording stands.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
