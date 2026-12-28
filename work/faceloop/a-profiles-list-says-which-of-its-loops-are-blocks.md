---
id: a-profiles-list-says-which-of-its-loops-are-blocks
kind: unit
title: An entry of a profile's loops is a drawn loop or a block of one, and the vocabulary's loop is only ever drawn
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
branch: faceloop/loop-entries
parent: a-profile-on-a-face-holds-that-faces-outline-or-a-hole
---

The first piece of U2 (`a-profile-on-a-face-holds-that-faces-outline-or-a-hole`),
cut out because it stands by itself and waits for no answer.

`LoopProgram` (`crates/editor-core/src/program.rs`) means two things: a loop in
the profile's vocabulary, and an entry of a profile's list of loops. Its `Each`
arm is only the second, so a block in a block can be written, and
`ProgramRefusal::NestedBlock` is there to refuse it. A face's own loop will be
another entry that is no loop of the vocabulary.

## Done when

- `ProfileProgram::loops` holds an entry type with two arms: a drawn loop, and a
  block (an index and a drawn loop). `LoopProgram` has no `Each`.
- `NestedBlock` and every arm, check and test that is there only because the
  type admitted a nested block are gone.
- `ProfileProgram::structure` is gone. It has no caller outside tests
  (check that): the tests that use it ask `partition`, or go.
- The entry type is written so that a third arm, holding no slot and a read of
  its own, can be added without touching a holder of a `LoopProgram`.
- The persisted form follows the type. Nothing is released, so no old form
  is read; committed documents and goldens are written again.
- No behaviour changes otherwise: no name, no refusal's text beyond the
  nested block's, no evaluation.

## Review

**Single, style**, letter M: a change of types that the compiler checks, whose
risk is a match arm that lumps two cases together.

## Closed

2026-12-26. `ProfileProgram::loops` holds `LoopEntry`
(`crates/editor-core/src/program.rs`): `Drawn(LoopProgram)`, or `Each` with its
index and the `LoopProgram` it repeats. A drawn loop goes into a list with
`.into()`. `LoopEntry` is one of the document's vocabularies, so the census of
their members reads it too. `structure` had only tests as callers; they ask
`partition`, whose pieces are now readable (`ProfilePartition::possible_pieces`).
