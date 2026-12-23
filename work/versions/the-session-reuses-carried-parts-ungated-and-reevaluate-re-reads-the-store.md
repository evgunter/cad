---
id: the-session-reuses-carried-parts-ungated-and-reevaluate-re-reads-the-store
kind: unit
title: same_resolver and the re-mount retire, Reevaluate re-reads the store, and Save writes back versions the folder lacks from the evaluation
status: closed
closed: 2026-12-04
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

## Closed

2026-12-04, PR 8217. The memo serves carried parts under any resolver (`same_resolver` and `PriorRun.resolver` retired; the re-mount had already gone with PR 8173). Save and save-as-new-document offer the landed evaluation as a version source after the session's own store, through `Evaluation::held_version`, which answers only bytes that hash to the pin (`HeldVersion::{Version, OffPin}`); the store's write door checks again. Single FULL review (Opus, the Fable outage) plus a fix pass; the orchestrator confirmed the pin-match and nested-walk rows with mutants (runs 47412968221, 47413043592). Filed: `a-reference-whose-version-the-folder-no-longer-holds-reads-no-standing` (P2). Dispatched during the outage: no model-compare row.
