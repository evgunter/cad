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

## 2026-12-07 — left over from PR 8726's delta review

- **The split and the Boolean differ on one containment finding.** Affected: `Loop(Boundary)`, `Loop(ArcSpan)` and `OneCircle` with a margin. The split renders validate's AtRest recourse, which offers "…or, if this distance is intended, tighten the tolerance below 3e-10 m". The Boolean's `Census(Containment)` ends in `Ending::Placement`, which offers no tolerance. Both read the census of a result an op built at one ε, so one of them is wrong: either the split's offer is unbacked, or the Boolean withholds a real lever. Decide which, and make the two doors agree. This was shown by the probe on `heldrecords/review-split-escalation-typed-f0dd77`.
- `CensusEscalation::of` matches each `CensusUnsupported` cause in full, but a new census `ValidationError` variant still falls to the outer `_ => None`. Make that match exhaustive too.
- The doc of `BooleanError::result_refused` should say that it keeps only the first in-band finding. A user who fixes that reading meets the next only on a re-run.
- `Census(SpanOverlap)` and `BooleanDecision::LineSpanPrecision` are two decisions, with two offer keys, for one precision limit. Fold them into one if nothing reads them apart.
