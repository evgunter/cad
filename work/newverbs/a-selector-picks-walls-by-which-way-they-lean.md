---
id: a-selector-picks-walls-by-which-way-they-lean
kind: unit
title: A geometric selector picks the faces whose normal leans against a pull direction (DRAFT-DESIGN DR3)
status: closed
opened: 2026-12-23
priority: P1
cost: M
parent: a-mould-draft-cannot-be-applied
branch: newverbs/lean-selector
closed: 2026-12-23
pr: 10206
---

DR3 of `docs/DRAFT-DESIGN.md`: an arm of `GeomPred`
(`crates/editor-core/src/names/geompred.rs`), decided on the levered sine
of the face's normal against the pull direction, with an in-band refusal,
added to `docs/SELECT-DESIGN.md` with the code, and reachable from Python.
It reads a body and needs nothing of the draft verb.

**Review: single, full; letter M.** The lever arm and what a curved face
answers take more than reading.
