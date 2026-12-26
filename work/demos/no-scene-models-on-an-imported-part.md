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
