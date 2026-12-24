---
id: a-stranded-source-at-a-creation-says-a-selection-names-cells
kind: issue
title: A creation over a source whose body was deleted answers with the words for a selection
status: open
opened: 2026-12-23
priority: P3
cost: E
---


## Finding

`bracket` is a named source whose body was deleted.

- `SessionOp::AddPattern` and `AddFusedPattern` of `bracket`,
  `RepointPlacements` of another source onto it, and `TakeFromProduct` of
  a copy of it all say "a selection names cells of a body, not the body: a
  body seat reads a node or one of its outputs". Nothing was selected.
- `Place` of `bracket` says the variable "is not in this document — pick a
  variable the document holds". The document holds it.

The document's insert says the same state as "bracket, a source whose body
is no longer in this document" (`EditError::SourceBodyGone`).

`Refusal::NotABodyRead` (`crates/viewer/src/session/refuse.rs`) holds the
operand alone, so its sentence cannot tell a selection from a source whose
body is gone; `required_read` (`crates/viewer/src/session.rs`) answers
`NoSuchVariable` for every variable that no output is behind.

The app's own Delete takes a body's readers with it, so a person meets this
in a document that another author wrote. Found by the review of PR 10194,
whose `review_each_door_answers_over_a_stranded_source` prints each answer.

## Fix

Where the refusal is made, the document is at hand: answer a refusal of its
own for a live source whose body is gone, with the insert's words.
