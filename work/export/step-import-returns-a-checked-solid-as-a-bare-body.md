---
id: step-import-returns-a-checked-solid-as-a-bare-body
kind: issue
title: StepImport::Solid returns a Body that already passed the at-rest gate, so exporting an imported solid validates it a second time
status: closed
opened: 2026-10-25
closed: 2026-12-24
priority: P3
cost: M
---

Filed by PRED's S18 fix pass (PR 5684, 2026-10-25), which made
`step_export::step_string` / `write_step` take `&topo::AtRestBody<f64>`.
`step_import`'s `StepImport::Solid { body }` hands back a `Body<f64>`
that has already passed `AtRestBody::validate` inside the importer. A
caller that round-trips import → export must therefore validate it
again, and the type forgets a check the importer made. If the
importer's gate is the at-rest gate, returning the `AtRestBody` itself
would carry that fact. Check first whether the importer's gate is
exactly the at-rest gate (tier 3) or a different one. The return type
is EXCH's to change.

- 2026-11-02 — moved from REIMPORT to EXPORT by `git mv` when REIMPORT merged into EXPORT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and REIMPORT had fallen far under it).

## Closed (2026-12-24, tracker clean-up): fixed

`StepImport::Solid`'s `body` is a `topo::AtRestBody<f64>` (`crates/step-import/src/lib.rs`), so a round trip hands it to the exporter as it stands.
