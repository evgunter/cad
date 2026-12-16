---
id: the-gate-refuses-a-side-change-crossing-without-reading-it-again-at-the-bodys-scalar
kind: issue
title: The at-rest gate refuses a side-change crossing uncertified: it does not read the change of side again at the body's scalar
status: open
opened: 2026-12-16
priority: P3
---

## Finding

The at-rest gate asks the embedding question of each solid's faces and reads a crossing again at the body's own scalar (`validate::solid_embedding_finding`, `crates/topo/src/validate.rs:13027`). A coincidence crossing names two stations, and the gate decides their distance at `SELF_INTERSECTION_GAP`: `BoundaryMeetsItself` inside the band, uncertified otherwise.

Main's wedge-clears work (cb4a5182e5) added a second witness, `Crossing::SideChange` (`crates/topo/src/clearance.rs:7987`): a path in one face's cell from one side of the other face's carrier to the other, each side decided past the band. It has no two stations to re-read. By orchestrator ruling (2026-12-16, option A) the gate refuses it fail-closed, `EmbeddingUncertified { WitnessUnverified { "a side change, not read again at the body's scalar" } }`. It never reads Ok, and it adds no reading.

So a body the engine shows crossing by a change of side is refused uncertified, not reported as the crossing it is.

## Next

Read the side change again at the body's scalar: the other face's carrier's signed distance at the path's two ends, each decided past the band. A side change that holds there is a crossing finding at rest; one that does not is the engine's witness not holding at this scalar, as for a coincidence.
