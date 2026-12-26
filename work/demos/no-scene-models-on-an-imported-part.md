---
id: no-scene-models-on-an-imported-part
kind: unit
title: No scene imports a STEP part and then models on it
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Import is used to read our own files back (`demos/tour/src/lib.rs`) and to draw other people's (`demos/wild`). Nobody cuts, drills, measures or fits anything to an imported body, which is what a person imports a part for: an adapter plate for a bought bracket, a case round a board. Whether a boolean holds on such a body is not known, and a refusal is a finding.

The EXPORT program has a question open with Ev on how a document holds an imported file (PR 11360), so this scene works on the kernel's bodies until that is answered.

## Read 2026-12-26 (nothing run)

By type nothing stands between an import and a boolean. `StepImport::Solid`'s `body` is documented as arriving finished (`topo::AtRestBody`), with `topo::validate_geometric` passed on it, and `topo::subtract` (`crates/topo/src/boolean/ops.rs`) takes two bodies of one finished type. So the scene is a direct call on what `import_step` answers, once its `Solid` variant is matched.
A search of `crates/step-import/tests` for a boolean on an imported body found none: the ones in `hollow_bodies_round_trip.rs` and in `one_record_forms_its_sets_first.rs`'s `glued` build the body first and then export it. Whether one holds is still open.
To start from: `demos/wild/src/main.rs` already imports other people's files through `import_step` with `ImportOptions::default()`.
