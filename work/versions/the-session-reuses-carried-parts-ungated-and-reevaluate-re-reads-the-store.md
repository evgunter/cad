---
id: the-session-reuses-carried-parts-ungated-and-reevaluate-re-reads-the-store
kind: unit
title: same_resolver and the re-mount retire, Reevaluate re-reads the store, and Save writes back versions the folder lacks from the evaluation
status: dispatched
branch: versions/the-session-reuses-parts-ungated
opened: 2026-12-03
priority: P0
cost: M
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
---


Unit 3 of the build cut from the X row (IDENTITY DI2 as ratified on PR 8166). Owner: the viewer session (`evalseam.rs`, `session.rs`; VSEAM's ground).

Letter M; review tier SINGLE, FULL. Dispatched during the Fable outage of 2026-12-04 (Ev: proceed on Opus): implementer Opus, no draw, no model-compare row.

- Retire `same_resolver` (`evalseam.rs`) and `Reevaluate`'s re-mount: the memo is not gated on resolver identity, since a version cannot change.
- `SessionOp::Reevaluate` re-reads the store (heads and held pins) and evaluates.
- Save writes back any pinned version its folder lacks from the parts the evaluation holds (pin-verified `Arc<ProfileDoc>`s in `eval/parts.rs`); confirm every carried part row holds its document first.
- The `evaluate(prior=)` docs in `pncad.pyi` and the session docs follow.

Must land after the store unit: before versions are kept, the gate protects a store that can change under a pin. No kernel code change; `PartStore::enter` is untouched.
