---
id: other-doors-fold-a-census-escalation-into-their-not-finished-refusal
kind: issue
title: Doors other than the split and the Boolean fold a census reading in band into their not-finished refusal
status: open
opened: 2026-12-07
priority: P2
cost: E
---


Found by `heldrecords/split-escalation-typed`'s sweep. That branch maps a finish whose every finding is a census reading in band (`topo::NotFinished::census_escalation`, `finish.rs`) to the split's `SplitFinishError::ResultEscalated` and the Boolean's `BooleanError::Escalated { decision: BooleanDecision::Census(_) }`. Every other door that finishes a body it built still folds the same reading into its not-finished variant, with no decision or margin:

- `crates/topo/src/shell.rs` `ShellError::NotValid` (the `Fed::NotFinished` arm);
- `crates/topo/src/finish.rs`, the leaf move door (`Replay::moved_by`), `MoveError::NotFinished`;
- `crates/sweep/src/extrude.rs` `ExtrudeError::NotFinished`, `loft.rs` `LoftError::NotFinished`, `path_sweep.rs` `PathSweepError::NotFinished`, `revolve/mod.rs` `RevolveError::NotFinished` (and `revolve/tube.rs` through it), `blend/surgery.rs` `BlendError::NotFinished`;
- `crates/editor-core/src/eval/wire.rs` and `eval/wire/distribute.rs` `NodeErrorKind::NotFinished`, `product.rs` `ProductError::ProductInvalid`;
- `crates/pncad/src/export.rs` `ComposeError::NotFinished` and `ProductError::ProductInvalid`;
- `crates/step-import/src/lib.rs` `StepImportError::TierInvalid`.

Each can call `census_escalation` at its one finish site, as the split and the Boolean do. Only the doors that hand records to their gate can reach one: a bare `Built::of` body is confirmed against no record, so its census reads nothing.

Also not mapped there: an in-band reading with no margin to carry (`CoincidentWedgesOverlapUndecided` with `TouchUnread::InBand`/`PieceInBand`, `ChartRegionError::RayExhausted`), which `CensusEscalation::of` leaves to the fault arm. The same holds for tier 3's own in-band findings (`PcurveCertifyError::Escalated`, `props_chart_junction_*`, the `*Escalated` validation variants), which `confirm_only` never sees, since tier 3 refuses before it runs.
