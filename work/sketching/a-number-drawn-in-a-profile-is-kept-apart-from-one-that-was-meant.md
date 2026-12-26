---
id: a-number-drawn-in-a-profile-is-kept-apart-from-one-that-was-meant
kind: unit
title: A number in a profile step can be sketched (drawn, not meant) or held where it was drawn, and the profile keeps its drawing
status: dispatched
opened: 2026-12-26
priority: P1
cost: H
branch: sketching/drawn-numbers
refs: [S40]
---

DESIGN `[sketches.drawn]`, `[sketches.fixed]`, `[sketches.drawing]`; W1
and W4 in `crates/editor-core/README.md`. This is the document's side,
with no relation and no solver.

## What

- A variable's definition can be *sketched*, naming the one profile whose
  steps read it. It is a `Length`, an `Angle` or a `Scalar`, never a
  `Count` or a choice. VR3 in `crates/editor-core/VARIABLES.md` gains it.
- A profile keeps its drawing: each sketched number, and each other value
  that it read, typed and keyed by variable, as they stood at the last act
  that wrote it. It persists bit-exactly and is in the content key.
- A sketched number can be *held* where it was drawn, which is a
  statement of its own.
- The edits: sketch a number, hold it, let it go, make it an ordinary
  value, and redraw. A changed value never writes the drawing (W4).
- A profile whose sketched numbers are all held evaluates at the drawn
  values. One with a loose number refuses and names every such number.
- The earlier form goes: `WitnessDatum`, `BranchCertification`,
  `ReWitness`, `ReWitnessBulk`, `WitnessBifurcation`, `WitnessSlot`, and
  their words in Python and the viewer. Ev approved that on PR 11481, and
  it closes `work/refs/S40.md`.

## Done when

A document holding such a profile saves, loads, evaluates and refuses as
above, and nothing of the earlier form is left.
