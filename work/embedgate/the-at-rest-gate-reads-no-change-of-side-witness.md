---
id: the-at-rest-gate-reads-no-change-of-side-witness
kind: issue
title: The at-rest gate refuses a change-of-side crossing as an unverified witness rather than telling it a finding
status: open
opened: 2026-12-16
priority: P2
cost: M
---

## Finding

Main's `clearance::Crossing` is now an enum (`crates/topo/src/clearance.rs:7950`):
- `Coincidence`: the verifier's two points within ε, `stations` and
  `distance`, what the gate's `Crossing` was before;
- `SideChange(Box<SideChange>)`: a path of one face shown to pass
  through the other by a change of side, each side decided past the band
  (`clearance.rs:7987`).

The merge of main into the gate (`embedgate/main-merge-1216`) brings it
to the at-rest gate's per-solid ask, `validate::solid_embedding_finding`
(`crates/topo/src/validate.rs:13026`). That ask read every crossing as a
coincidence: it re-read the two stations at the body's scalar under
`SELF_INTERSECTION_GAP` and told `BoundaryMeetsItself` there.

As merged, a `Coincidence` is read as before. A `SideChange` refuses as
`EmbeddingUncertified { refusal: WitnessUnverified { a, b, .. }, width:
Cell }` (`validate.rs:13074`). It never reads as embedded, and it claims
no finding the gate did not read at the body's scalar. But it names a
definite crossing as a refusal.

## Asked

How the at-rest gate tells a change-of-side witness. Two candidates:
- a finding of its own, beside `BoundaryMeetsItself`. It would carry the
  path, the two signed distances and the crossing's place, and the gate
  would re-read the two ends' signs at the body's scalar, as it re-reads
  a coincidence's distance.
- `BoundaryMeetsItself` widened to hold either witness.

It is a design fork, for the orchestrator's designers.
